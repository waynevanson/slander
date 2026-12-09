{
  description = "Slander - a top-down LAN night simulator with Bevy and SpacetimeDB";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

    devenv = {
      url = "github:cachix/devenv/v2.1.2";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      devenv,
      rust-overlay,
      ...
    }@inputs:
    let
      inherit (nixpkgs) lib;

      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];

      forAllSystems = lib.genAttrs systems;

      mkPkgs =
        system:
        import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
          config.allowUnfreePredicate =
            pkg:
            builtins.elem (lib.getName pkg) [
              "spacetimedb"
            ];
        };

      mkRust =
        pkgs:
        let
          toolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
        in
        {
          inherit toolchain;
          rustPlatform = pkgs.makeRustPlatform {
            cargo = toolchain;
            rustc = toolchain;
          };
        };
    in
    {
      packages = forAllSystems (
        system:
        let
          pkgs = mkPkgs system;
          rust = mkRust pkgs;
          game = pkgs.callPackage ./nix/game.nix {
            inherit (rust) rustPlatform;
          };
          spacetime = pkgs.callPackage ./nix/spacetimedb.nix { };
        in
        {
          default = game;
          inherit game spacetime;
          spacetimedb = spacetime;
        }
      );

      devShells = forAllSystems (
        system:
        let
          pkgs = mkPkgs system;
        in
        {
          default = devenv.lib.mkShell {
            inherit inputs pkgs;
            modules = [ ./devenv.nix ];
          };
        }
      );

      apps = forAllSystems (
        system:
        let
          pkgs = mkPkgs system;
          rust = mkRust pkgs;
          game = pkgs.callPackage ./nix/game.nix {
            inherit (rust) rustPlatform;
          };
          spacetime = pkgs.callPackage ./nix/spacetimedb.nix { };
        in
        {
          default = {
            type = "app";
            program = "${game}/bin/lan-night";
            meta.description = "Run Slander";
          };
          lan-night = {
            type = "app";
            program = "${game}/bin/lan-night";
            meta.description = "Run Slander";
          };
          spacetime = {
            type = "app";
            program = "${spacetime}/bin/spacetime";
            meta.description = "SpacetimeDB 2.17.0 CLI from the upstream release";
          };
        }
      );

      nixosModules = {
        default = import ./nix/spacetimedb-module.nix;
        spacetimedb = import ./nix/spacetimedb-module.nix;
      };

      formatter = forAllSystems (system: (mkPkgs system).nixfmt);
    };
}
