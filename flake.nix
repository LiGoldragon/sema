{
  description = "Independent Sema v0 Rust read/print and structural checks";
  inputs.nixpkgs.url = "path:/nix/store/31w94yhfpllma9jnlgavjkzsfs548ijx-source";
  outputs = { self, nixpkgs }:
    let
      pkgs = import nixpkgs { system = "x86_64-linux"; };
      checked = pkgs.stdenv.mkDerivation {
        pname = "sema-v0";
        version = "0.1.0";
        src = pkgs.lib.cleanSourceWith {
          src = ./.;
          filter = path: type:
            let relative = pkgs.lib.removePrefix (toString ./. + "/") (toString path);
            in relative == "src" || relative == "tests" ||
               pkgs.lib.hasPrefix "src/" relative || relative == "tests/rust.rs" ||
               builtins.elem relative [ "Cargo.toml" "Cargo.lock" ];
        };
        nativeBuildInputs = [ pkgs.rustc pkgs.cargo ];
        buildPhase = ''
          export HOME="$TMPDIR" CARGO_HOME="$TMPDIR/cargo"
          cargo test --locked --offline
          cargo build --locked --offline --release
        '';
        installPhase = ''
          mkdir -p "$out/bin"
          cp target/release/sema-v0 "$out/bin/"
        '';
      };
    in {
      checks.x86_64-linux.sema-v0 = checked;
      packages.x86_64-linux.default = checked;
    };
}
