{
  description = "Disk cleanup for AI coding agents, with undo";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f (import nixpkgs { inherit system; }));
    in
    {
      packages = forAllSystems (pkgs: rec {
        agentdisk = pkgs.rustPlatform.buildRustPackage {
          pname = "agentdisk";
          version = "0.4.2";
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
          cargoBuildFlags = [ "-p" "agentdisk" ];
          meta = {
            description = "The honest disk report for AI coding agents.";
            homepage = "https://github.com/laaielichter/Agentdisk";
            license = pkgs.lib.licenses.mit;
            mainProgram = "agentdisk";
            platforms = pkgs.lib.platforms.unix;
          };
        };
        default = agentdisk;
      });

      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = [ pkgs.cargo pkgs.rustc ];
        };
      });
    };
}
