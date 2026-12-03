{
  description = "litchee — async, builder-pattern Rust client for the Lichess API";

  # The toolchain pin lives in rust-projects, not here. Do not add a
  # rust-toolchain.toml: the dev shell materializes the shared one at the
  # project root so rustup and Nix agree, and there is only ever one pin to
  # bump. The pin tracks the latest stable Rust, and this crate's MSRV follows
  # it: raise rust-version in Cargo.toml whenever this input is updated to a
  # new toolchain (CI's MSRV job reads that field).
  inputs.rust-projects.url = "github:obazin/rust-projects";

  outputs =
    { rust-projects, ... }:
    rust-projects.forEachSystem (
      lib:
      let
        # rustc's own LLVM tools, from the same pinned channel as the shell's
        # toolchain (whose manifest hash covers every component), for the
        # audit's coverage: llvm-profdata must read the profile format of
        # rustc's LLVM. Built apart so the toolchain on PATH stays the one
        # rust-projects pins.
        pinnedChannel = (fromTOML (builtins.readFile lib.toolchainFile)).toolchain.channel;
        llvmTools = lib.mkToolchain {
          file = builtins.toFile "rust-toolchain.toml" ''
            [toolchain]
            channel = "${pinnedChannel}"
            components = ["llvm-tools"]
            profile = "minimal"
          '';
          sha256 = lib.toolchainSha256;
        };
        llvmToolsDirectory = "${llvmTools}/lib/rustlib/${lib.pkgs.stdenv.hostPlatform.rust.rustcTarget}/bin";
      in
      lib.mkRustProject {
        name = "litchee";
        src = ./.;

        # For the dev shell: the native deps below, plus the release
        # automation `just` drives (see justfile) — git-cliff generates the
        # changelog and gh publishes the GitHub release. cargo-edit, which
        # bumps the version, cargo-nextest and cargo-audit come from the
        # shared shell.
        #
        # The audit's measuring tools (`scripts/audit.py`, `just audit`):
        # Python with lizard (function complexity and duplication)
        # and PyYAML (reading the vendored spec), and cargo-llvm-cov for line
        # coverage, reading profiles with `llvmTools` above.
        extra = [
          lib.pkgs.cmake
          lib.pkgs.pkg-config
          lib.pkgs.just
          lib.pkgs.git-cliff
          lib.pkgs.gh
          (lib.pkgs.python3.withPackages (packages: [
            packages.lizard
            packages.pyyaml
          ]))
          lib.pkgs.cargo-llvm-cov
        ];

        env = {
          LLVM_COV = "${llvmToolsDirectory}/llvm-cov";
          LLVM_PROFDATA = "${llvmToolsDirectory}/llvm-profdata";
        };

        # …and for the package/checks derivations: `aws-lc-sys` (the rustls
        # backend reqwest pulls in) builds its native library with CMake, and
        # pkg-config is needed by some -sys deps.
        nativeBuildInputs = [
          lib.pkgs.cmake
          lib.pkgs.pkg-config
        ];
      }
    );
}
