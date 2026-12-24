{
  description = "Verus, a formal verifier for Rust, from its prebuilt releases";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
    }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };

      # Each verus release is tied to an exact rust version, so bump these together.
      version = "0.2026.12.20.7c69201";
      rustToolchain = pkgs.rust-bin.stable."1.100.1".minimal;
    in
    {
      packages.${system}.default = pkgs.stdenv.mkDerivation {
        pname = "verus";
        inherit version;
        src = pkgs.fetchzip {
          url = "https://github.com/verus-lang/verus/releases/download/release/${version}/verus-${version}-x86-linux.zip";
          hash = "sha256-+LoUNM4EI4JFPWptSbWBo6wgapLP+DgdVMxbeiurIgA=";
        };
        nativeBuildInputs = with pkgs; [
          autoPatchelfHook
          makeWrapper
        ];
        buildInputs = [
          pkgs.stdenv.cc.cc.lib
          rustToolchain
        ];
        dontStrip = true;
        installPhase = ''
          mkdir -p $out/libexec/verus
          cp verus cargo-verus rust_verify vstd.vir version.json lib*.{rlib,so} $out/libexec/verus
          for bin in verus cargo-verus; do
            makeWrapper $out/libexec/verus/$bin $out/bin/$bin \
              --set VERUS_USE_RUSTUP 0 \
              --set VERUS_Z3_PATH ${pkgs.z3}/bin/z3
          done
        '';
      };
    };
}
