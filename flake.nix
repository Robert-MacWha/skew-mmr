{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    verus = {
      url = "path:./flakes/verus";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.rust-overlay.follows = "rust-overlay";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
      verus,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };

        # Must match the rust version in flakes/verus
        rustToolchain = pkgs.rust-bin.stable."1.100.1".default.override {
          extensions = [
            "rust-src"
            "llvm-tools"
          ];
          targets = [ "wasm32-unknown-unknown" ];
        };
      in
      {
        devShells = {
          default = pkgs.mkShell {
            packages = with pkgs; [
              rustToolchain
              rust-analyzer
              foundry
              solc

              circom
              nodejs_24
              pnpm
              just
              elan
              (python3.withPackages (ps: [ ps.matplotlib ]))
            ]
            ++ lib.optional (system == "x86_64-linux") verus.packages.${system}.default;

            shellHook = "export FOUNDRY_SOLC=${pkgs.solc}/bin/solc";
          };
        };
      }
    );
}
