#!/usr/bin/env python3
"""The deterministic audit: measures the tree with tools, turns each measure
into a score with fixed thresholds, and writes the report and a snapshot.

    python3 scripts/audit.py [--date YYYY-MM-DD] [--skip-advisories]
    python3 scripts/audit.py --check [--skip-advisories]
    python3 scripts/audit.py --rules-only [--files FILE...]
    just audit

What: every number comes from a command whose output is parsed, never from a
reading of the code. The same tree with the same toolchain (the dev shell pins
every tool: rustc, clippy, rustfmt, cargo-llvm-cov, lizard) gives the same
score. The report says which commit it measured and whether the working tree
was clean.

Why: an audit whose findings come from a reading varies with the reader; this
one varies only with the code. What no command can check (exhaustive error
mapping, builder ergonomics, naming beyond a blocklist) is listed at the end of
the report and left to a review, which never changes the score.

How: run inside the dev shell. It writes audit/<date>-audit.md and
audit/<date>-audit.json and nothing else in the repository (scratch files go
to the system's temporary directory; coverage builds into
target/llvm-cov-target/). The newest audit/*-audit.json older than this run
gives the delta.

The metrics, their thresholds and the dimension weights are the `METRICS` and
`DIMENSIONS` tables below. Changing one changes what every later score means:
record the change in the report it first applies to.

Standard library only, besides lizard (function complexity, duplication) and
PyYAML (the vendored spec), which the dev shell's Python carries.
"""

import atexit
import csv
import datetime
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

REPOSITORY = Path(__file__).resolve().parent.parent
os.chdir(REPOSITORY)

# ── Scoring tables ──────────────────────────────────────────────────────────

# The five dimensions, in priority order, and their weights.
DIMENSIONS = [
    {"key": "correctness", "title": "Correctness", "weight": 0.3},
    {"key": "robustness", "title": "Robustness", "weight": 0.25},
    {"key": "isolation", "title": "Isolation", "weight": 0.2},
    {"key": "simplicity", "title": "Simplicity", "weight": 0.15},
    {"key": "readability", "title": "Readability", "weight": 0.1},
]

# Each metric scores 10 at `good` or better, 0 at `bad` or worse, linearly in
# between (`good` above `bad` for a measure where more is better). A
# dimension's score is the mean of its metrics' scores. A `gate` metric is one
# the CI check (`--check`) requires at its good value: a pass/fail fact (the
# suite, clippy, rustfmt, rustdoc, a rule) rather than a measure to improve.
METRICS = [
    {"key": "failing_suites", "dimension": "correctness", "good": 0, "bad": 1, "gate": True,
     "title": "Test suite failing (unit, integration and doc tests)"},
    {"key": "clippy_warnings", "dimension": "correctness", "good": 0, "bad": 20, "gate": True,
     "title": "Clippy warnings (the crate's `[lints]` and `clippy.toml`)"},
    {"key": "panics_per_10k", "dimension": "correctness", "good": 0, "bad": 10,
     "title": "`unwrap`/`expect`/`panic!`/`todo!`/`unimplemented!` per 10,000 code lines of production Rust"},
    {"key": "rule_violations", "dimension": "robustness", "good": 0, "bad": 10, "gate": True,
     "title": "Mechanically checked violations of the non-negotiable rules and hygiene"},
    {"key": "line_coverage", "dimension": "robustness", "good": 80, "bad": 40,
     "title": "Line coverage of production code in `src/` (`#[cfg(test)]` items left out), %"},
    {"key": "untested_operations", "dimension": "robustness", "good": 0, "bad": 5, "gate": True,
     "title": "Spec operations no integration test mocks (rule 5)"},
    {"key": "consistency_gates_failing", "dimension": "robustness", "good": 0, "bad": 3, "gate": True,
     "title": "Consistency gates failing"},
    {"key": "large_files_percent", "dimension": "isolation", "good": 0, "bad": 10,
     "title": "Production files over 400 code lines, % of files"},
    {"key": "near_cap_files_percent", "dimension": "isolation", "good": 0, "bad": 10,
     "title": "Rust files over 80 % of the 900-line cap, % of files"},
    {"key": "duplicated_lines_percent", "dimension": "simplicity", "good": 3, "bad": 10,
     "title": "Duplicated production code lines, %"},
    {"key": "complex_functions_percent", "dimension": "simplicity", "good": 0, "bad": 5,
     "title": "Functions of cyclomatic complexity over 10, % of functions"},
    {"key": "unformatted_files", "dimension": "readability", "good": 0, "bad": 10, "gate": True,
     "title": "Files rustfmt would change"},
    {"key": "rustdoc_warnings", "dimension": "readability", "good": 0, "bad": 5, "gate": True,
     "title": "rustdoc warnings"},
    {"key": "broken_doc_references", "dimension": "readability", "good": 0, "bad": 10, "gate": True,
     "title": "Paths named in the docs that do not exist"},
    {"key": "naming_violations", "dimension": "readability", "good": 0, "bad": 50, "gate": True,
     "title": "Single-letter or abbreviated bindings and parameters (naming rule)"},
]

LARGE_FILE_CODE_LINES = 400
FILE_LINE_CAP = 900
NEAR_CAP_FRACTION = 0.8
# The function cap (20 body lines) leaves little room for branching: McCabe's
# own threshold of 10 is the one that still discriminates at that size.
COMPLEX_FUNCTION_CYCLOMATIC = 10
# lizard's duplicate finder reports blocks of at least this many tokens: its
# fixed default, which its command line offers no option to change.
LIZARD_DUPLICATE_TOKENS = 70

SPECIFICATION_DIRECTORY = Path("reference/lichess-api/doc/specs")

# Spec operations the client never requests over HTTP, so no integration test
# can mock them, each with the reason.
OPERATIONS_WITHOUT_REQUEST = {
    "oauth": "the authorization page a browser opens; the client only builds its URL (`authorization_url`)",
}

# Identifiers CLAUDE.md's naming rule forbids, besides every single lowercase
# letter: the abbreviations a reviewer would ask to spell out. A name imposed
# by an external API is a method or trait item, never a binding, so bindings
# carry no exception.
ABBREVIATIONS = {
    "arg", "args", "attr", "buf", "cb", "cfg", "cnt", "conf", "ctx", "db",
    "dir", "elem", "err", "ev", "evt", "idx", "len", "msg", "num", "obj",
    "opt", "opts", "param", "params", "pos", "ptr", "req", "res", "resp",
    "ret", "tmp", "val",
}

# ── Command line ────────────────────────────────────────────────────────────

command_line = sys.argv[1:]


def option(name):
    """The value following `name` on the command line, if any."""
    if name not in command_line:
        return None
    position = command_line.index(name)
    return command_line[position + 1] if position + 1 < len(command_line) else None


audit_date = option("--date") or datetime.date.today().isoformat()
skip_advisories = "--skip-advisories" in command_line
# `--rules-only [--files FILE...]`: run the rule checks alone, on the sites in
# FILE... when given, and exit non-zero on a violation (fit for a git hook).
rules_only = "--rules-only" in command_line
# `--check`: the full audit, exiting non-zero when it fails the CI check (§ The
# CI check below). CI runs it; the report is written either way.
checking = "--check" in command_line


def files_option():
    """The paths after `--files`, up to the next flag, normalised; `None` without it."""
    if "--files" not in command_line:
        return None
    paths = []
    for argument in command_line[command_line.index("--files") + 1:]:
        if argument.startswith("--"):
            break
        paths.append(os.path.normpath(argument))
    return set(paths)


only_files = files_option()

scratch = Path(tempfile.mkdtemp(prefix="litchee-audit-"))
atexit.register(shutil.rmtree, scratch, ignore_errors=True)
ledger = []

# ── Running commands ────────────────────────────────────────────────────────


def run(command, environment=None):
    """Runs `command` through the shell from the repository root."""
    result = subprocess.run(
        command,
        shell=True,
        capture_output=True,
        text=True,
        env={**os.environ, **(environment or {})},
    )
    return {"code": result.returncode, "output": result.stdout + result.stderr}


def check(title, command, summarise, environment=None):
    """Runs a ledger check, records its verdict, and returns its summary."""
    print(f"audit: {title}", file=sys.stderr)
    result = run(command, environment)
    summary = summarise(result)
    ledger.append({
        "title": title,
        "command": command.replace(str(scratch), "<scratch>"),
        "passed": summary["passed"],
        "result": summary["text"],
    })
    return {**result, **summary}


def record(title, command, passed, result):
    """Records a ledger entry the script computed itself."""
    ledger.append({"title": title, "command": command, "passed": passed, "result": result})


def rounded(value, digits=2):
    """`value` rounded for the report, with integers kept integral."""
    value = round(value, digits)
    return int(value) if value == int(value) else value


def lines_of(text):
    return text.split("\n")


# ── The tree ────────────────────────────────────────────────────────────────

commit = run("git rev-parse --short HEAD")["output"].strip()
branch = run("git rev-parse --abbrev-ref HEAD")["output"].strip()
# The audit's own outputs do not make the tree it measures dirty; untracked
# files are listed one by one so a new audit/ directory is recognised too.
dirty_files = [
    line
    for line in lines_of(run("git status --porcelain --untracked-files=all")["output"])
    if line and not re.search(r" audit/\d{4}-\d{2}-\d{2}-audit\.(md|json)$", line)
]
tracked = sorted(line for line in lines_of(run("git ls-files")["output"]) if line)
rust_files = [file for file in tracked if file.endswith(".rs") and Path(file).is_file()]


def blanked(text):
    """`text` with every character but a newline turned into a space."""
    return re.sub(r"[^\n]", " ", text)


def is_identifier_character(character):
    return character.isalnum() or character == "_"


def literal_end(text, start):
    """The comment or literal starting at `start`, as `(end, opening, closing)`:
    its exclusive end and the lengths of the delimiters that stay visible
    (both 0 for a comment, which is blanked whole); `None` when none starts
    there."""
    if text.startswith("//", start):
        end = text.find("\n", start)
        return (len(text) if end == -1 else end), 0, 0
    if text.startswith("/*", start):
        return block_comment_end(text, start), 0, 0
    raw = re.match(r'b?r(#*)"', text[start:start + 260])
    if raw and (start == 0 or not is_identifier_character(text[start - 1])):
        closing = '"' + raw.group(1)
        end = text.find(closing, start + raw.end())
        return (len(text) if end == -1 else end + len(closing)), raw.end(), len(closing)
    if text[start] == '"':
        return quoted_end(text, start, '"'), 1, 1
    if text[start] == "'":
        character = re.match(r"'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]+\}|.)|[^\\'\n])'", text[start:start + 14])
        if character:
            return start + character.end(), 1, 1
    return None


def block_comment_end(text, start):
    """The end of the (possibly nested) block comment opening at `start`."""
    depth, position = 0, start
    while position < len(text):
        if text.startswith("/*", position):
            depth, position = depth + 1, position + 2
        elif text.startswith("*/", position):
            depth, position = depth - 1, position + 2
            if depth == 0:
                return position
        else:
            position += 1
    return len(text)


def quoted_end(text, start, quote):
    position = start + 1
    while position < len(text) and text[position] != quote:
        position += 2 if text[position] == "\\" else 1
    return min(position + 1, len(text))


def strip_rust(text):
    """Rust `text` with its comments blanked and the contents of its string and
    character literals blanked (delimiters kept), line count preserved, so a
    search or a brace count reads code and never prose or data."""
    pieces, position, copied = [], 0, 0
    while position < len(text):
        found = literal_end(text, position) if text[position] in "/\"'rb" else None
        if found is None:
            position += 1
            continue
        end, opening, closing = found
        inner_start = position + opening
        inner_end = max(inner_start, end - closing)
        pieces.append(text[copied:inner_start])
        pieces.append(blanked(text[inner_start:inner_end]))
        pieces.append(text[inner_end:end])
        position = copied = end
    pieces.append(text[copied:])
    return "".join(pieces)


code_cache = {}


def code_of(file):
    """The code of a Rust `file`, comments and literal contents blanked."""
    if file not in code_cache:
        code_cache[file] = strip_rust(Path(file).read_text(encoding="utf-8"))
    return code_cache[file]


# `#[cfg(test)]` or `#[cfg(all(test, …))]`: an item only test builds compile.
TEST_ONLY_ATTRIBUTE = re.compile(r"^\s*#\[cfg\((?:test|all\((?:[^()]|\([^()]*\))*\btest\b(?:[^()]|\([^()]*\))*\))\)\]")


def rust_test_lines(code):
    """The lines (1-based) of each test-only item of a Rust file, wherever it
    sits: the attribute through the item's closing brace, or the `;` that ends
    it outside any bracket."""
    content = lines_of(code)
    marked = set()
    index = 0
    while index < len(content):
        if not TEST_ONLY_ATTRIBUTE.match(content[index]):
            index += 1
            continue
        cursor = index + 1
        # Further attributes, possibly over several lines, before the item.
        while cursor < len(content) and re.match(r"^\s*#\[", content[cursor]):
            brackets = 0
            while True:
                brackets += content[cursor].count("[") - content[cursor].count("]")
                cursor += 1
                if brackets <= 0 or cursor >= len(content):
                    break
        last = item_end(content, cursor)
        marked.update(range(index + 1, last + 2))
        index = last + 1
    return marked


def item_end(content, cursor):
    """The index of the line that ends the item starting at line `cursor`: its
    closing brace, or a `;` outside any bracket before a brace opens."""
    braces, brackets = 0, 0
    for position in range(cursor, len(content)):
        for character in content[position]:
            if character == "{":
                braces += 1
            elif character == "}":
                braces -= 1
                if braces == 0:
                    return position
            elif character in "([":
                brackets += 1
            elif character in ")]":
                brackets -= 1
            elif character == ";" and braces == 0 and brackets == 0:
                return position
    return len(content) - 1


def test_only_files(candidates):
    """Rust files only tests compile: those a parent declares as
    `#[cfg(test)] mod name;` (further attributes may sit between)."""
    found = set()
    for file in candidates:
        content = lines_of(code_of(file))
        is_root = re.search(r"(^|/)(main|lib|mod)\.rs$", file)
        directory = str(Path(file).parent) if is_root else file[:-3]
        for index, line in enumerate(content[:-1]):
            if not TEST_ONLY_ATTRIBUTE.match(line):
                continue
            following = index + 1
            while following < len(content) - 1 and re.match(r"^\s*#\[", content[following]):
                following += 1
            declaration = re.match(
                r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;", content[following]
            )
            if declaration:
                found.add(f"{directory}/{declaration.group(1)}.rs")
                found.add(f"{directory}/{declaration.group(1)}/mod.rs")
    return found


source_files = [file for file in rust_files if file.startswith("src/")]
production = sorted(set(source_files) - test_only_files(source_files))
test_lines = {file: rust_test_lines(code_of(file)) for file in production}


def is_test_line(file, line):
    return line in test_lines.get(file, set())


def production_lines(file):
    """The 1-based numbers of the code lines of a production file: not blank,
    not comment, not tests."""
    return [
        index + 1
        for index, line in enumerate(lines_of(code_of(file)))
        if line.strip() and not is_test_line(file, index + 1)
    ]


sizes = [{"file": file, "lines": len(production_lines(file))} for file in production]
production_code_lines = sum(size["lines"] for size in sizes)

# ── Rule checks ─────────────────────────────────────────────────────────────


def code_sites(pattern, files, include_tests=True):
    """`file:line` of each match of `pattern` in the code (comments blanked,
    string contents emptied) of `files`."""
    expression = re.compile(pattern)
    sites = []
    for file in files:
        for index, line in enumerate(lines_of(code_of(file))):
            if not include_tests and is_test_line(file, index + 1):
                continue
            if expression.search(line):
                sites.append(f"{file}:{index + 1}")
    return sites


def raw_sites(pattern, files):
    """`file:line` of each match of `pattern` in the raw text of `files`."""
    expression = re.compile(pattern)
    sites = []
    for file in files:
        for index, line in enumerate(lines_of(Path(file).read_text(encoding="utf-8"))):
            if expression.search(line):
                sites.append(f"{file}:{index + 1}")
    return sites


def unprefixed_dtos():
    """Public types of `src/api/` and `src/model/` decoded from the API (they
    derive `Deserialize`) whose name does not start with `Lichess` (rule 4).
    Private wire helpers (an error body read only to build an error variant)
    never reach a caller, so they are not the DTOs the rule names."""
    sites = []
    homes = [file for file in production if file.startswith(("src/api/", "src/model/"))]
    for file in homes:
        content = lines_of(code_of(file))
        for index, line in enumerate(content):
            item = re.match(r"^\s*pub(?:\([^)]*\))?\s+(?:struct|enum)\s+(\w+)", line)
            if not item or item.group(1).startswith("Lichess") or is_test_line(file, index + 1):
                continue
            if re.search(r"derive\([^)]*\bDeserialize\b", preceding_attributes(content, index), re.S):
                sites.append(f"{file}:{index + 1}: {item.group(1)}")
    return sites


def preceding_attributes(content, index):
    """The attribute lines above line `index`, back to the line that ends an
    earlier item; blank lines (blanked doc comments among them) are passed
    over."""
    gathered = []
    cursor = index - 1
    while cursor >= 0:
        stripped = content[cursor].strip()
        if stripped.endswith(("}", ";", "{")) and not stripped.startswith("#"):
            break
        gathered.append(stripped)
        cursor -= 1
    return "\n".join(reversed(gathered))


def forbidden(name):
    return name != "_" and (re.fullmatch(r"_?[a-z]", name) or name.lstrip("_") in ABBREVIATIONS)


def pattern_names(pattern):
    """The bindings a pattern introduces: lowercase identifiers not followed by
    `::` or `(`, with type ascriptions (`name: Type`) cut off."""
    names = []
    for part in split_top_level(pattern):
        part = part.split(":")[0]
        for match in re.finditer(r"\b([a-z_][a-z0-9_]*)\b(?!\s*(?:::|\(|!))", part):
            if match.group(1) not in {"mut", "ref", "self", "move", "in"}:
                names.append(match.group(1))
    return names


def split_top_level(text):
    """`text` split at the commas outside any bracket (the `>` of `->` and `=>`
    closes none)."""
    parts, depth, current = [], 0, ""
    text = text.replace("->", "  ").replace("=>", "  ")
    for character in text:
        if character in "([{<":
            depth += 1
        elif character in ")]}>":
            depth -= 1
        if character == "," and depth == 0:
            parts.append(current)
            current = ""
        else:
            current += character
    return parts + [current]


def balanced_parentheses(text, start):
    """The text inside the parentheses opening at `start`."""
    depth = 0
    for position in range(start, len(text)):
        if text[position] == "(":
            depth += 1
        elif text[position] == ")":
            depth -= 1
            if depth == 0:
                return text[start + 1:position]
    return ""


BINDING_SITES = [
    # `let name`, `let (first, second)`, `let mut name: Type`
    re.compile(r"\blet\s+(?:mut\s+)?(\([^=]*?\)|[a-z_][a-z0-9_]*)"),
    # `for name in`, `for (first, second) in`
    re.compile(r"\bfor\s+(.+?)\s+in\b"),
    # closure parameters in argument, binding, arm or block position
    re.compile(r"(?:[(,={]\s*|=>\s*|\bmove\s+)\|([^|]*)\|"),
    # a tuple-variant pattern in an arm, guard or `let`: `Some(name) =>`,
    # `Event::Featured(name) if …`, `Err(name) =`
    re.compile(
        r"\b[A-Z]\w*(?:::[A-Z]\w*)*\(\s*(?:ref\s+)?(?:mut\s+)?([a-z_][a-z0-9_]*)\s*\)\s*(?:=>|if\b|=(?![=>]))"
    ),
]


def function_parameters(code):
    """`(offset, parameter list)` of every `fn` in `code`, generics skipped
    with their brackets balanced (`<F: Fn(u8) -> u8>` included)."""
    for match in re.finditer(r"\bfn\s+\w+\s*", code):
        position = match.end()
        if position < len(code) and code[position] == "<":
            depth = 0
            while position < len(code):
                if code.startswith("->", position):
                    position += 2
                    continue
                depth += {"<": 1, ">": -1}.get(code[position], 0)
                position += 1
                if depth == 0:
                    break
        while position < len(code) and code[position].isspace():
            position += 1
        if position < len(code) and code[position] == "(":
            yield match.start(), balanced_parentheses(code, position)


def abbreviated_names():
    """Single-letter or abbreviated bindings and parameters in every Rust file
    git knows about (the naming rule applies to tests and examples too)."""
    sites = set()
    for file in rust_files:
        code = code_of(file)
        for expression in BINDING_SITES:
            for match in expression.finditer(code):
                for name in pattern_names(match.group(1)):
                    if forbidden(name):
                        sites.add((file, code.count("\n", 0, match.start(1)) + 1, name))
        for offset, parameters in function_parameters(code):
            for parameter in split_top_level(parameters):
                name = parameter.split(":")[0].replace("mut ", "").strip()
                if re.fullmatch(r"[a-z_][a-z0-9_]*", name) and forbidden(name):
                    sites.add((file, code.count("\n", 0, offset) + 1, name))
    return [f"{file}:{line}: `{name}`" for file, line, name in sorted(sites)]


RULE_CHECKS = [
    {
        "rule": "rule 2",
        "title": "`too_many_lines` allowed under `src/` (the function cap holds there without exception)",
        "sites": lambda: code_sites(r"(allow|expect)\([^)]*clippy::too_many_lines", source_files),
    },
    {
        "rule": "rule 4",
        "title": "Public types decoded from the API without the `Lichess` prefix",
        "sites": unprefixed_dtos,
    },
    {
        "rule": "naming",
        "title": "Single-letter or abbreviated bindings and parameters",
        "sites": abbreviated_names,
        "metric": "naming_violations",
    },
    {
        "rule": "hygiene",
        "title": "`dbg!`, `println!`, `eprintln!`, `print!`, `eprint!` in production code",
        "sites": lambda: code_sites(r"\b(dbg|e?println|e?print)!\(", production, include_tests=False),
    },
    {
        "rule": "hygiene",
        "title": "`TODO` / `FIXME` / `XXX` left in Rust sources",
        "sites": lambda: raw_sites(r"\b(TODO|FIXME|XXX)\b", rust_files),
    },
]

rule_results = [{**rule_check, "sites": rule_check["sites"]()} for rule_check in RULE_CHECKS]


def violations_counted_by(metric):
    return sum(
        len(rule_check["sites"])
        for rule_check in rule_results
        if rule_check.get("metric", "rule_violations") == metric
    )


rule_violations = violations_counted_by("rule_violations")
naming_violations = violations_counted_by("naming_violations")
record(
    "Rule checks",
    f"{len(RULE_CHECKS)} searches (§ Rule checks)",
    rule_violations + naming_violations == 0,
    f"{rule_violations} rule and hygiene violations, {naming_violations} naming violations",
)

if rules_only:
    found = [
        f"{rule_check['rule']} — {rule_check['title']}: {site}"
        for rule_check in rule_results
        for site in rule_check["sites"]
        if only_files is None or site.split(":")[0] in only_files
    ]
    for violation in found:
        print(violation, file=sys.stderr)
    sys.exit(0 if not found else 1)

if not os.environ.get("LLVM_PROFDATA") or shutil.which("lizard") is None:
    print(
        "audit: run inside the dev shell (direnv / nix develop): coverage needs LLVM_PROFDATA, and complexity needs lizard",
        file=sys.stderr,
    )
    sys.exit(2)

# ── Correctness ─────────────────────────────────────────────────────────────

coverage_file = scratch / "coverage.lcov"


def production_line_coverage():
    """Covered over instrumented lines of production code, from the LCOV
    report's per-line records: `#[cfg(test)]` items sit in the concern files
    (rule 1) and are nearly all covered, so they are left out, as are files
    only tests compile."""
    covered, instrumented, file = 0, 0, None
    for line in lines_of(coverage_file.read_text()):
        if line.startswith("SF:"):
            source = Path(line[3:])
            relative = source.relative_to(REPOSITORY).as_posix() if source.is_relative_to(REPOSITORY) else None
            file = relative if relative in test_lines else None
        elif line.startswith("DA:") and file is not None:
            number, hits = (int(field) for field in line[3:].split(",")[:2])
            if not is_test_line(file, number):
                instrumented += 1
                covered += hits > 0
    return rounded(100 * covered / instrumented) if instrumented else 0


def summarise_tests(result):
    counts = re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed", result["output"])
    passed = sum(int(count[0]) for count in counts)
    failed = sum(int(count[1]) for count in counts)
    coverage = production_line_coverage() if coverage_file.exists() else 0
    return {
        "passed": result["code"] == 0,
        "coverage": coverage,
        "text": f"{passed} passed, {failed} failed; line coverage {coverage} %",
    }


# Doc tests run in a second, uninstrumented pass: llvm-cov needs a nightly
# toolchain to instrument them, and the suite is only whole with them.
tests = check(
    "Tests, with coverage",
    f"cargo llvm-cov --all-features --lcov --output-path {coverage_file} "
    "--ignore-filename-regex '(/tests/|/examples/|/target/|/\\.cargo/|/reference/)' "
    "&& cargo test --all-features --doc",
    summarise_tests,
)


def cargo_diagnostics(output):
    """Compiler diagnostics of a `--message-format=json` cargo run, deduplicated."""
    seen = set()
    for line in lines_of(output):
        if not line.startswith("{"):
            continue
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        if message.get("reason") != "compiler-message":
            continue
        diagnostic = message["message"]
        if diagnostic["level"] not in ("warning", "error") or not diagnostic["spans"]:
            continue
        span = diagnostic["spans"][0]
        seen.add(f"{span['file_name']}:{span['line_start']}: {diagnostic['message']}")
    return sorted(seen)


def summarise_diagnostics(noun):
    def summarise(result):
        diagnostics = cargo_diagnostics(result["output"])
        return {
            "passed": result["code"] == 0 and not diagnostics,
            "diagnostics": diagnostics,
            "text": f"{len(diagnostics)} {noun}",
        }

    return summarise


clippy = check(
    "Clippy",
    "cargo clippy --all-targets --all-features --message-format=json --quiet",
    summarise_diagnostics("warnings or errors"),
)

panic_sites = code_sites(
    r"\.unwrap\(\)|\.expect\(|\b(panic|todo|unimplemented)!\(", production, include_tests=False
)

# ── Robustness: spec operations and consistency gates ───────────────────────


def specification_operations():
    """`(METHOD, path template, operationId)` of every operation of the vendored spec."""
    import yaml

    specification = yaml.safe_load((SPECIFICATION_DIRECTORY / "lichess-api.yaml").read_text())
    operations = []
    for path, entry in specification["paths"].items():
        definition = yaml.safe_load((SPECIFICATION_DIRECTORY / entry["$ref"]).read_text()) if "$ref" in entry else entry
        for method, operation in definition.items():
            if method in ("get", "post", "put", "patch", "delete", "head"):
                operations.append((method.upper(), path, operation.get("operationId", "?")))
    return sorted(operations, key=lambda operation: (operation[1], operation[0]))


def mocked_requests():
    """`(METHOD or None, path)` of every wiremock mock in `tests/`."""
    requests = []
    for file in (file for file in rust_files if file.startswith("tests/")):
        text = Path(file).read_text(encoding="utf-8")
        for chain in re.findall(r"Mock::given\((.*?)\.(?:respond_with|mount)\b", text, re.S):
            method = re.search(r'\bmethod\("([A-Z]+)"\)', chain)
            for path in re.findall(r'\bpath\("([^"]+)"\)', chain):
                requests.append((method.group(1) if method else None, path))
    return requests


def untested_operations():
    """Spec operations no mock in `tests/` answers: the method matches (or the
    mock takes any) and the path fills the template's `{parameters}`. Without
    the vendored spec nothing can be compared: the metric takes its bad value
    and the consistency gate below names the cause."""
    requests = mocked_requests()
    untested = []
    if not (SPECIFICATION_DIRECTORY / "lichess-api.yaml").exists():
        bad = next(metric["bad"] for metric in METRICS if metric["key"] == "untested_operations")
        return {"operations": 0, "mocks": len(requests), "untested": ["the vendored spec is not checked out"] * bad}
    operations = specification_operations()
    for method, template, identifier in operations:
        if identifier in OPERATIONS_WITHOUT_REQUEST:
            continue
        expression = re.compile(
            "^" + re.sub(r"\\\{[^}]+\\\}", "[^/]+", re.escape(template)) + "$"
        )
        if not any(
            expression.match(path) and mocked in (None, method) for mocked, path in requests
        ):
            untested.append(f"{method} {template} ({identifier})")
    return {"operations": len(operations), "mocks": len(requests), "untested": untested}


print("audit: spec operations against integration tests", file=sys.stderr)
operation_coverage = untested_operations()
record(
    "Spec operations against integration tests",
    "every operation of `reference/lichess-api/doc/specs/lichess-api.yaml` against the `Mock::given(…)` chains of `tests/*.rs`",
    not operation_coverage["untested"],
    f"{operation_coverage['operations']} operations, {operation_coverage['mocks']} mocks; "
    f"{len(operation_coverage['untested'])} untested; exempt: {', '.join(sorted(OPERATIONS_WITHOUT_REQUEST))}",
)


def msrv_gate():
    """Cargo.toml's `rust-version` follows the toolchain the dev shell pins."""
    declared = re.search(r'^rust-version\s*=\s*"([^"]+)"', Path("Cargo.toml").read_text(), re.M)
    toolchain = Path("rust-toolchain.toml")
    pinned = re.search(r'^channel\s*=\s*"([^"]+)"', toolchain.read_text(), re.M) if toolchain.exists() else None
    declared_version = declared.group(1) if declared else "none"
    pinned_version = pinned.group(1) if pinned else "none"
    declared_parts = declared_version.split(".")
    passed = bool(declared and pinned) and pinned_version.split(".")[: len(declared_parts)] == declared_parts
    record(
        "MSRV follows the pinned toolchain",
        "`rust-version` in Cargo.toml against `channel` in rust-toolchain.toml",
        passed,
        f"rust-version {declared_version}, pinned {pinned_version}",
    )
    return {"passed": passed}


consistency_gates = [
    check("900-line file cap", "./scripts/check-file-size.sh", lambda result: {
        "passed": result["code"] == 0,
        "text": ([line for line in lines_of(result["output"]) if line.strip()] or [f"exit {result['code']}"])[-1],
    }),
    msrv_gate(),
    check(
        "Vendored spec at the recorded commit",
        "git submodule status reference/lichess-api",
        lambda result: {
            "passed": result["code"] == 0 and result["output"].startswith(" "),
            "text": "checked out at the recorded commit"
            if result["output"].startswith(" ")
            else "not initialised, or not at the recorded commit",
        },
    ),
]

# ── Isolation and simplicity: size, complexity, duplication ─────────────────

large_files = sorted(
    (size for size in sizes if size["lines"] > LARGE_FILE_CODE_LINES),
    key=lambda size: (-size["lines"], size["file"]),
)


def physical_line_count(file):
    """Lines as `check-file-size.sh` counts them (awk's `NR`): newlines, plus
    an unterminated last line."""
    text = Path(file).read_text(encoding="utf-8")
    return text.count("\n") + (1 if text and not text.endswith("\n") else 0)


near_cap_threshold = int(FILE_LINE_CAP * NEAR_CAP_FRACTION)
near_cap_files = sorted(
    (
        {"file": file, "lines": physical_line_count(file)}
        for file in rust_files
        if physical_line_count(file) > near_cap_threshold
    ),
    key=lambda size: (-size["lines"], size["file"]),
)

production_list = scratch / "production-files.txt"
production_list.write_text("\n".join(production))


def summarise_functions(result):
    functions = []
    for fields in csv.reader(io.StringIO(result["output"])):
        if len(fields) < 10 or not fields[0].isdigit():
            continue
        entry = {
            "file": fields[6],
            "name": fields[7],
            "cyclomatic": int(fields[1]),
            "start": int(fields[9]),
        }
        if not is_test_line(entry["file"], entry["start"]):
            functions.append(entry)
    return {
        "passed": result["code"] == 0,
        "functions": functions,
        "text": f"{len(functions)} production functions measured",
    }


functions = check(
    "Function complexity (lizard)",
    f"lizard -l rust --csv -f {production_list}",
    summarise_functions,
)["functions"]
complex_functions = sorted(
    (entry for entry in functions if entry["cyclomatic"] > COMPLEX_FUNCTION_CYCLOMATIC),
    key=lambda entry: (-entry["cyclomatic"], entry["file"], entry["start"]),
)


def import_lines(file):
    """The 1-based numbers of the lines of `file`'s `use` declarations."""
    marked, inside = set(), False
    for index, line in enumerate(lines_of(code_of(file))):
        if re.match(r"^\s*(?:pub(?:\([^)]*\))?\s+)?use\s", line):
            inside = True
        if inside:
            marked.add(index + 1)
            inside = ";" not in line
    return marked


def summarise_duplication(result):
    """Blocks lizard reports, keeping the copies' production code lines
    outside `use` declarations (identical imports are not duplication anyone
    can remove); a block counts when two copies keep lines. The rate is over
    production code lines."""
    code_lines = {file: set(production_lines(file)) - import_lines(file) for file in production}
    clones, duplicated = [], {}
    for block in re.findall(r"Duplicate block:\n-+\n(.*?)\n\^+", result["output"], re.S):
        copies = []
        for snippet in lines_of(block):
            match = re.match(r"^(.*):(\d+) ~ (\d+)$", snippet.strip())
            if not match or match.group(1) not in code_lines:
                continue
            file, start, end = match.group(1), int(match.group(2)), int(match.group(3))
            kept = {line for line in range(start, end + 1) if line in code_lines[file]}
            if kept:
                copies.append((file, start, end, kept))
        if len(copies) < 2:
            continue
        for file, _, _, kept in copies:
            duplicated.setdefault(file, set()).update(kept)
        clones.append({
            "lines": max(end - start + 1 for _, start, end, _ in copies),
            "copies": [f"{file}:{start}" for file, start, _, _ in copies],
        })
    duplicated_count = sum(len(kept) for kept in duplicated.values())
    percent = rounded(100 * duplicated_count / production_code_lines) if production_code_lines else 0
    clones.sort(key=lambda clone: (-clone["lines"], clone["copies"]))
    # lizard exits 1 when a function passes its own complexity warning
    # threshold; the duplicate report is printed either way.
    return {
        "passed": result["code"] in (0, 1),
        "percent": percent,
        "clones": clones,
        "text": f"{len(clones)} duplicated blocks, {percent} % of production code lines",
    }


duplication = check(
    "Duplication (lizard)",
    f"lizard -l rust -Eduplicate -f {production_list}",
    summarise_duplication,
)

# ── Readability: formatting, rustdoc, doc references ────────────────────────

rustfmt = check("rustfmt", "cargo fmt --all -- --check -l", lambda result: {
    "passed": result["code"] == 0,
    "files": sorted({line for line in lines_of(result["output"]) if line.endswith(".rs")}),
    "text": f"{len({line for line in lines_of(result['output']) if line.endswith('.rs')})} files would change",
})
rustdoc = check(
    "rustdoc",
    "cargo doc --no-deps --all-features --message-format=json --quiet",
    summarise_diagnostics("warnings"),
)

REFERENCE_ROOTS = ("src/", "tests/", "examples/", "scripts/", "reference/", ".github/", ".claude/", "audit/")


def broken_doc_references():
    """Paths the living docs name in backticks or links, starting with a folder
    the repository uses, that resolve to nothing from the repository root.
    Placeholders (`<…>`, `*`, `{…}`) are skipped; CHANGELOG.md is history and
    todo.md names files yet to exist, so neither is read."""
    documents = ["CLAUDE.md", "README.md", "PKCE_GUIDE.md"] + [
        file for file in tracked if re.match(r"^\.claude/.*\.md$", file)
    ]
    broken = set()
    for document in (document for document in documents if Path(document).exists()):
        for index, line in enumerate(lines_of(Path(document).read_text(encoding="utf-8"))):
            for match in re.finditer(r"`([^`\s]+)`|\]\(([^)\s#]+)", line):
                candidate = match.group(1) or match.group(2)
                path = re.sub(r"[),.;]+$", "", re.sub(r"[:#].*$", "", candidate))
                if not path.startswith(REFERENCE_ROOTS) or re.search(r"[<>*{}$]|\.\.\.", path):
                    continue
                if not Path(path).exists():
                    broken.add(f"{document}:{index + 1}: {path}")
    return sorted(broken)


doc_references = broken_doc_references()
record(
    "Paths named in the docs",
    "every rooted path in backticks or links in CLAUDE.md, README.md, PKCE_GUIDE.md and `.claude/**/*.md`",
    not doc_references,
    f"{len(doc_references)} do not exist",
)

# ── Advisories (reported, never scored) ─────────────────────────────────────


def advisories():
    if skip_advisories:
        return {"skipped": True}
    print("audit: advisories", file=sys.stderr)
    result = subprocess.run("cargo audit --json --quiet", shell=True, capture_output=True, text=True)
    try:
        report, _ = json.JSONDecoder().raw_decode(result.stdout[result.stdout.index("{"):])
    except ValueError:
        tail = [line for line in lines_of(result.stdout + result.stderr) if line.strip()]
        return {"error": tail[-1] if tail else f"exit {result.returncode}"}
    return {
        "database": report.get("database", {}).get("last-updated", "unknown"),
        "vulnerabilities": [
            f"{entry['advisory']['id']} {entry['package']['name']} {entry['package']['version']}: {entry['advisory']['title']}"
            for entry in report["vulnerabilities"]["list"]
        ],
        "warnings": [
            f"{entry['kind']} {entry['package']['name']} {entry['package']['version']}"
            + (f": {entry['advisory']['id']}" if entry.get("advisory") else "")
            for group in (report.get("warnings") or {}).values()
            for entry in group
        ],
    }


advisory_report = advisories()

# ── Scores ──────────────────────────────────────────────────────────────────


def percent_of(part, whole):
    return rounded(100 * part / whole) if whole else 0


values = {
    "failing_suites": 0 if tests["passed"] else 1,
    "clippy_warnings": len(clippy["diagnostics"]),
    "panics_per_10k": rounded(10000 * len(panic_sites) / production_code_lines) if production_code_lines else 0,
    "rule_violations": rule_violations,
    "naming_violations": naming_violations,
    "line_coverage": tests["coverage"],
    "untested_operations": len(operation_coverage["untested"]),
    "consistency_gates_failing": sum(1 for gate in consistency_gates if not gate["passed"]),
    "large_files_percent": percent_of(len(large_files), len(production)),
    "near_cap_files_percent": percent_of(len(near_cap_files), len(rust_files)),
    "duplicated_lines_percent": duplication["percent"],
    "complex_functions_percent": percent_of(len(complex_functions), len(functions)),
    "unformatted_files": len(rustfmt["files"]),
    "rustdoc_warnings": len(rustdoc["diagnostics"]),
    "broken_doc_references": len(doc_references),
}


def metric_score(metric, value):
    fraction = (value - metric["bad"]) / (metric["good"] - metric["bad"])
    return rounded(min(10, max(0, fraction * 10)))


metrics = [
    {**metric, "value": values[metric["key"]], "score": metric_score(metric, values[metric["key"]])}
    for metric in METRICS
]
dimensions = []
for dimension in DIMENSIONS:
    own = [metric["score"] for metric in metrics if metric["dimension"] == dimension["key"]]
    dimensions.append({**dimension, "score": rounded(sum(own) / len(own))})
total = rounded(10 * sum(dimension["weight"] * dimension["score"] for dimension in dimensions), 1)

# ── The CI check ────────────────────────────────────────────────────────────

# A change passes when every gate metric sits at its good value and the score
# has not fallen below the newest snapshot committed at HEAD. That snapshot is
# read from git, not from disk, so a run never becomes its own baseline; a
# change that improves the score commits a new snapshot to raise the bar.


def committed_baseline():
    names = sorted(
        name
        for name in lines_of(run("git ls-tree --name-only HEAD audit/")["output"])
        if re.fullmatch(r"audit/\d{4}-\d{2}-\d{2}-audit\.json", name)
    )
    if not names:
        return None
    # stdout alone: a git warning on stderr must not reach the JSON parser.
    shown = subprocess.run(["git", "show", f"HEAD:{names[-1]}"], capture_output=True, text=True)
    try:
        return {"total": json.loads(shown.stdout)["total"], "file": names[-1]}
    except (ValueError, KeyError, TypeError):
        return {"total": None, "file": names[-1]}


baseline = committed_baseline()
check_failures = [
    f"{metric['title']}: {metric['value']} (the gate requires {metric['good']})"
    for metric in metrics
    if metric.get("gate") and metric["score"] < 10
]
if baseline and baseline["total"] is None:
    check_failures.append(f"The committed baseline `{baseline['file']}` holds no readable total")
elif baseline and total < baseline["total"]:
    check_failures.append(
        f"Score {total} % is below the committed baseline's {baseline['total']} % (`{baseline['file']}`)"
    )

# ── Previous run ────────────────────────────────────────────────────────────

audit_directory = Path("audit")
audit_directory.mkdir(exist_ok=True)
snapshot_name = f"{audit_date}-audit.json"
earlier = sorted(
    file.name
    for file in audit_directory.glob("*-audit.json")
    if re.fullmatch(r"\d{4}-\d{2}-\d{2}-audit\.json", file.name) and file.name < snapshot_name
)
previous = json.loads((audit_directory / earlier[-1]).read_text()) if earlier else None

# ── Report ──────────────────────────────────────────────────────────────────

snapshot = {
    "date": audit_date,
    "commit": commit,
    "branch": branch,
    "clean": not dirty_files,
    "total": total,
    "dimensions": {dimension["key"]: dimension["score"] for dimension in dimensions},
    "metrics": {metric["key"]: {"value": metric["value"], "score": metric["score"]} for metric in metrics},
    "size": {"productionFiles": len(production), "productionCodeLines": production_code_lines},
}


def shown_command(command):
    """A ledger command as code, or as prose when it is a description (it holds backticks)."""
    escaped = command.replace("|", "\\|")
    return escaped if "`" in command else f"`{escaped}`"


def signed(value):
    value = rounded(value)
    return f"+{value}" if value > 0 else f"{value}"


def bulleted(items, limit=None):
    if not items:
        return "_None._"
    shown = items if limit is None else items[:limit]
    text = "\n".join(f"- {item}" for item in shown)
    if limit is not None and len(items) > limit:
        text += f"\n- … and {len(items) - limit} more"
    return text


def previous_dimension(dimension):
    if not previous:
        return "—"
    before = previous["dimensions"][dimension["key"]]
    return f"{before} ({signed(dimension['score'] - before)})"


def previous_total():
    if not previous:
        return "—"
    return f"{previous['total']} % ({signed(total - previous['total'])}), {previous['date']} at `{previous['commit']}`"


def previous_value(metric):
    if not previous or metric["key"] not in previous["metrics"]:
        return "—"
    return str(previous["metrics"][metric["key"]]["value"])


def tree_state():
    if not dirty_files:
        return " · clean working tree"
    return f" · **working tree not clean** ({len(dirty_files)} changed paths): the figures describe the files on disk, not the commit"


def check_lines():
    against = (
        f"the {baseline['total']} % of `{baseline['file']}`, the newest snapshot committed at `{commit}`"
        if baseline
        else "no committed snapshot (none at HEAD yet), so only the gates apply"
    )
    lines = [
        "`just audit --check`, which CI runs, fails when a gate metric (marked in § Metrics) is off its good value or the score falls below the committed baseline: here "
        + against
        + ".",
        "",
    ]
    if not check_failures:
        return lines + ["**Passes.**"]
    return lines + ["**Fails:**", "", *(f"- {failure}" for failure in check_failures)]


def advisory_lines():
    if advisory_report.get("skipped"):
        return ["_Skipped (`--skip-advisories`)._"]
    if "error" in advisory_report:
        return [f"- **cargo audit:** not available — {advisory_report['error']}"]
    return [
        f"- **cargo audit, database of {advisory_report['database']}:** "
        f"{len(advisory_report['vulnerabilities'])} vulnerabilities, {len(advisory_report['warnings'])} warnings",
        *(f"  - {entry}" for entry in advisory_report["vulnerabilities"] + advisory_report["warnings"]),
    ]


report = [
    "# litchee — deterministic audit",
    "",
    f"**Date:** {audit_date} · **Commit:** `{commit}` on `{branch}`{tree_state()}",
    "",
    f"**Score: {total} %** · **CI check: {'fails' if check_failures else 'passes'}**",
    "",
    "Produced by `scripts/audit.py` (`just audit`). Every figure comes from a command; the thresholds and weights are the script's `METRICS` and `DIMENSIONS` tables. "
    f"Size: {len(production)} production files, {production_code_lines} code lines of Rust (comments, blank lines, `#[cfg(test)]` items, `tests/` and `examples/` excluded).",
    "",
    "## Score",
    "",
    "| Dimension | Weight | Score /10 | Previous |",
    "| --- | --- | --- | --- |",
    *(
        f"| {dimension['title']} | {rounded(dimension['weight'] * 100)} % | {dimension['score']} | {previous_dimension(dimension)} |"
        for dimension in dimensions
    ),
    f"| **Total** | | **{total} %** | {previous_total()} |",
    "",
    "Total = ("
    + " + ".join(f"{dimension['weight']} × {dimension['score']}" for dimension in dimensions)
    + ") × 10.",
    "",
    "## CI check",
    "",
    *check_lines(),
    "",
    "## Metrics",
    "",
    "A metric scores 10 at its good value or better, 0 at its bad value or worse, linearly between. A dimension scores the mean of its metrics. A gate metric must sit at its good value for the CI check to pass.",
    "",
    "| Dimension | Metric | Gate | Value | Good | Bad | Score | Previous value |",
    "| --- | --- | --- | --- | --- | --- | --- | --- |",
    *(
        f"| {metric['dimension']} | {metric['title']} | {'yes' if metric.get('gate') else ''} | {metric['value']} | {metric['good']} | {metric['bad']} | {metric['score']} | {previous_value(metric)} |"
        for metric in metrics
    ),
    "",
    "## Ledger",
    "",
    "| Check | Command | Passed | Result |",
    "| --- | --- | --- | --- |",
    *(
        f"| {entry['title']} | {shown_command(entry['command'])} | {'yes' if entry['passed'] else '**no**'} | {entry['result'].replace('|', chr(92) + '|')} |"
        for entry in ledger
    ),
    "",
    "## Rule checks",
    "",
]
for rule_check in rule_results:
    report += [
        f"### {rule_check['rule']} — {rule_check['title']}: {len(rule_check['sites'])}",
        "",
        bulleted([f"`{site}`" if ": " not in site else site for site in rule_check["sites"]], 40),
        "",
    ]
report += [
    "## Where the figures come from",
    "",
    f"### Spec operations no integration test mocks: {len(operation_coverage['untested'])} of {operation_coverage['operations']}",
    "",
    bulleted(operation_coverage["untested"]),
    "",
    "Exempt, never requested by the client: "
    + "; ".join(f"`{identifier}`, {reason}" for identifier, reason in sorted(OPERATIONS_WITHOUT_REQUEST.items()))
    + ".",
    "",
    f"### Production files over {LARGE_FILE_CODE_LINES} code lines: {len(large_files)} of {len(production)}",
    "",
    bulleted([f"`{size['file']}` — {size['lines']}" for size in large_files]),
    "",
    f"### Rust files over {near_cap_threshold} lines ({rounded(NEAR_CAP_FRACTION * 100)} % of the {FILE_LINE_CAP}-line cap): {len(near_cap_files)} of {len(rust_files)}",
    "",
    bulleted([f"`{size['file']}` — {size['lines']}" for size in near_cap_files]),
    "",
    f"### Functions of cyclomatic complexity over {COMPLEX_FUNCTION_CYCLOMATIC}: {len(complex_functions)} of {len(functions)}",
    "",
    bulleted([f"`{entry['file']}:{entry['start']}` `{entry['name']}` — {entry['cyclomatic']}" for entry in complex_functions]),
    "",
    f"### Duplicated blocks (at least {LIZARD_DUPLICATE_TOKENS} tokens): {len(duplication['clones'])}",
    "",
    bulleted(
        [f"{clone['lines']} lines: " + ", ".join(f"`{copy}`" for copy in clone["copies"]) for clone in duplication["clones"]],
        30,
    ),
    "",
    f"### Panicking calls in production Rust: {len(panic_sites)}",
    "",
    bulleted([f"`{site}`" for site in panic_sites]),
    "",
    f"### Clippy: {len(clippy['diagnostics'])}",
    "",
    bulleted(clippy["diagnostics"], 30),
    "",
    f"### rustdoc: {len(rustdoc['diagnostics'])}",
    "",
    bulleted(rustdoc["diagnostics"], 30),
    "",
    f"### Unformatted files: {len(rustfmt['files'])}",
    "",
    bulleted([f"`{file}`" for file in rustfmt["files"]]),
    "",
    f"### Paths named in the docs that do not exist: {len(doc_references)}",
    "",
    bulleted(doc_references),
    "",
    "## Advisories (not scored)",
    "",
    "They depend on the day's advisory database, not only on the tree, so they are reported here and kept out of the score.",
    "",
    *advisory_lines(),
    "",
    "## Not checked mechanically",
    "",
    "No command can tell these apart from correct code, so the score does not cover them; a review reads for them:",
    "",
    "- every error the API can return mapped to a specific variant (rule 3);",
    "- requests with optional parameters exposed through builders (rule 6);",
    "- unit tests for every pure internal function (rule 5), beyond what line coverage shows;",
    "- a concern kept to one flat file unless it outgrew the cap (rule 1), and DTOs living with the concern they serve;",
    "- `macro_rules!` bodies sidestepping the function cap (rule 2);",
    "- names and structure borrowed from the projects the inspiration policy names;",
    "- naming beyond the abbreviation blocklist, and whether a reader can follow the code.",
    "",
]

(audit_directory / f"{audit_date}-audit.md").write_text("\n".join(report), encoding="utf-8")
(audit_directory / snapshot_name).write_text(json.dumps(snapshot, indent=4) + "\n", encoding="utf-8")
summary = ", ".join(f"{dimension['key']} {dimension['score']}" for dimension in dimensions)
previous_note = f"; previous {previous['total']} % on {previous['date']}" if previous else ""
print(f"audit/{audit_date}-audit.md — {total} % ({summary}){previous_note}")
for failure in check_failures:
    print(f"audit check: {failure}", file=sys.stderr)
print(f"audit check: {'fails' if check_failures else 'passes'}", file=sys.stderr)
if checking and check_failures:
    sys.exit(1)
