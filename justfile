# litchee — task runner. Run `just` (or `just --list`) to see recipes.
#
# Release tooling lives in the Nix dev shell (`nix develop`): git-cliff generates
# the changelog, cargo-edit's `set-version` bumps Cargo.toml, and gh publishes the
# GitHub release. All recipes assume you run them from inside `nix develop`.

repo := "obazin/litchee"

# Recipe arguments also reach the shell as "$@", so a recipe can pass them on
# without re-splitting a path that holds a space.
set positional-arguments

# Default recipe: list everything.
default:
    @just --list

# --- Size limits (CLAUDE.md rule 2) ------------------------------------------

# Check both halves of the size rule, exactly as CI does.
check-size: check-file-size check-fn-size

# No .rs file git knows about may exceed 900 physical lines (ignored files
# and the vendored spec submodule are never enumerated).
check-file-size:
    ./scripts/check-file-size.sh

# No function under src/ may exceed 20 lines (clippy::too_many_lines, threshold
# in clippy.toml). tests/ and examples/ are outside the boundary and each carry
# a file-level allow saying so.
check-fn-size:
    cargo clippy --all-targets --all-features -- -D warnings

# --- Audit -------------------------------------------------------------------

# Tests and coverage, clippy, spec operations against integration tests, size,
# complexity, duplication, rule checks (CLAUDE.md's non-negotiables that a
# search can see) and doc references, scored with fixed thresholds
# (scripts/audit.py's METRICS table). Writes audit/<date>-audit.md and its JSON
# snapshot, which the next run compares against.
#   just audit                    # everything; cargo audit needs the network
#   just audit --skip-advisories  # offline
#   just audit --check            # non-zero when a gate fails or the score drops (CI adds --skip-advisories)
#   just audit --rules-only       # the rule checks alone, non-zero on a violation
#
# Run the deterministic audit and write its dated report.
audit *ARGUMENTS:
    python3 scripts/audit.py "$@"

# --- Spec conformance ----------------------------------------------------------

# Every example of the vendored spec against the crate's types: fails when one
# does not decode, loses a documented field, or is not mapped to a type in
# tests/spec_conformance.rs. Mocks cannot catch this: they encode what we
# believe the API sends. Needs the submodule.
#
# Decode every example of the vendored spec with the crate's types.
conformance:
    python3 scripts/spec-conformance.py

# --- Release automation ------------------------------------------------------

# LEVEL is `patch`, `minor`, or `major`:
#   just release patch     # 0.1.3 -> 0.1.4
#   just release minor     # 0.1.3 -> 0.2.0
#   just release major     # 0.1.3 -> 1.0.0
# Pauses to show the notes and confirm before touching the remote (publishing is
# outward-facing), then commits the bump, tags, pushes, runs CI on the release
# tag and waits for it, and creates the release.
#
# Bump the version, regenerate the changelog, tag, push, and publish a release.
release level: _require-clean
    #!/usr/bin/env bash
    set -euo pipefail
    case "{{level}}" in
      patch|minor|major) ;;
      *) echo "level must be patch, minor, or major (got '{{level}}')"; exit 2 ;;
    esac

    # 0. Releases are cut from the default branch (the tag becomes GitHub's
    #    `--latest`); refuse other branches unless explicitly overridden.
    branch="$(git rev-parse --abbrev-ref HEAD)"
    if [ "${branch}" != "main" ] && [ "${ALLOW_RELEASE_BRANCH:-}" != "1" ]; then
      echo "Refusing to release from '${branch}' (expected main)." >&2
      echo "Set ALLOW_RELEASE_BRANCH=1 to override." >&2
      exit 1
    fi

    # 1. Bump the crate version in Cargo.toml (and Cargo.lock).
    cargo set-version --bump "{{level}}"
    version="$(grep -m1 '^version = ' Cargo.toml | cut -d'"' -f2)"
    tag="v${version}"
    echo "▶ Preparing ${tag} on ${branch}"

    # 2. Regenerate the full changelog. For the release body, take the same
    #    section but drop the redundant `## [vX]` heading (`--strip all` only
    #    removes the header/footer, not the body's version heading) — the GitHub
    #    release title already carries the version.
    git cliff --tag "${tag}" --output CHANGELOG.md
    notes="$(mktemp -t litchee-notes.XXXXXX)"
    git cliff --tag "${tag}" --unreleased --strip all | grep -v '^## \[' > "${notes}"

    # 3. Show the notes and gate the outward-facing steps on confirmation.
    #    `read` fails at EOF (non-TTY stdin); `|| true` keeps `set -e` from
    #    skipping the abort/revert branch below.
    echo "──────── release notes for ${tag} ────────"
    cat "${notes}"
    echo "──────────────────────────────────────────"
    reply=""
    read -r -p "Publish ${tag} with these notes? [y/N] " reply || true
    if [[ "${reply}" != "y" && "${reply}" != "Y" ]]; then
      echo "Aborted — reverting the version bump."
      git checkout -- Cargo.toml Cargo.lock 2>/dev/null || true
      git checkout -- CHANGELOG.md 2>/dev/null || rm -f CHANGELOG.md
      rm -f "${notes}"
      exit 1
    fi

    # 4. Commit the bump + changelog and create an annotated tag.
    git add Cargo.toml Cargo.lock CHANGELOG.md
    git commit -m "chore(release): ${tag}"
    git tag -a "${tag}" -m "litchee ${version}"

    # 5. Push the branch and the tag.
    git push --follow-tags

    # 6. CI does not run on pushes to main (a PR's checks already cover what it
    #    lands, see ci.yml), and this push bypasses the PR, so run CI on the
    #    release tag, which pins exactly the released tree, and wait for it
    #    before publishing. A gh error here must reach the recovery message, so
    #    no gh call may trip `set -e`.
    commit="$(git rev-parse HEAD)"
    run=""
    if gh workflow run CI --ref "${tag}"; then
      lookups=0
      while [ -z "${run}" ] && [ "${lookups}" -lt 30 ]; do
        run="$(gh run list --workflow CI --event workflow_dispatch --commit "${commit}" --limit 1 --json databaseId --jq '.[0].databaseId // empty' || true)"
        lookups=$((lookups + 1))
        [ -n "${run}" ] || sleep 2
      done
    fi
    if [ -z "${run}" ] || ! gh run watch "${run}" --exit-status; then
      kept="release-notes-${tag}.md"
      cp "${notes}" "${kept}"
      rm -f "${notes}"
      echo "✗ ${tag} is pushed but not published: CI did not pass on it." >&2
      if [ -n "${run}" ]; then
        echo "  Run: https://github.com/{{repo}}/actions/runs/${run}" >&2
        echo "  A flaky failure: gh run rerun ${run} --failed, then watch it." >&2
      else
        echo "  The CI run could not be started or found: gh workflow run CI --ref ${tag}" >&2
      fi
      echo "  A real failure: fix it on main and release a new patch; don't publish ${tag}." >&2
      echo "  Once CI is green on ${tag}, publish with:" >&2
      echo "    gh release create ${tag} --title \"litchee ${version}\" --notes-file ${kept} --latest --verify-tag" >&2
      exit 1
    fi

    # 7. Publish from the generated notes. If publishing fails after the push,
    #    the commit and tag are already on the remote — keep the notes and
    #    print an idempotent retry so a re-run of `just release` (which would
    #    bump *again*) is never needed.
    if ! gh release create "${tag}" \
      --title "litchee ${version}" \
      --notes-file "${notes}" \
      --latest --verify-tag; then
      kept="release-notes-${tag}.md"
      cp "${notes}" "${kept}"
      echo "✗ gh release failed, but ${tag} is already pushed. Retry with:" >&2
      echo "    gh release create ${tag} --title \"litchee ${version}\" --notes-file ${kept} --latest --verify-tag" >&2
      rm -f "${notes}"
      exit 1
    fi
    rm -f "${notes}"
    echo "✔ Published https://github.com/{{repo}}/releases/tag/${tag}"

# Preview the notes for the NEXT release at LEVEL without changing anything.
#
#   just release-preview minor
release-preview level:
    #!/usr/bin/env bash
    set -euo pipefail
    current="$(grep -m1 '^version = ' Cargo.toml | cut -d'"' -f2)"
    IFS='.' read -r major minor patch <<< "${current}"
    case "{{level}}" in
      patch) patch=$((patch + 1)) ;;
      minor) minor=$((minor + 1)); patch=0 ;;
      major) major=$((major + 1)); minor=0; patch=0 ;;
      *) echo "level must be patch, minor, or major (got '{{level}}')"; exit 2 ;;
    esac
    next="${major}.${minor}.${patch}"
    echo "Next {{level}} version: ${next} (from ${current})"
    git cliff --tag "v${next}" --unreleased --strip all | grep -v '^## \['

# Regenerate CHANGELOG.md from the full history (no bump, no release).
changelog:
    git cliff --output CHANGELOG.md

# Fail if the working tree has uncommitted changes.
_require-clean:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ -n "$(git status --porcelain)" ]; then
      echo "working tree is not clean — commit or stash first" >&2
      exit 1
    fi
