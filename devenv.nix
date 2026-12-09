{
  inputs ? { },
  pkgs,
  lib,
  ...
}:

# devenv evaluates the flake in the pure Nix store, so its automatic PWD
# detection is empty. These low-priority defaults keep the working root relative
# to the shell's cwd and put mutable state under /tmp. A real devenv CLI injects
# normal-priority values for the same options and takes precedence.
#
# The SpacetimeDB node is a devenv service (nix/devenv/spacetimedb.nix).
# Publishing a module is a separate process and script
# (nix/devenv/spacetimedb-publish.nix) because one node can host many
# databases and modules.
let
  rust = import ./nix/rust-toolchain.nix { inherit pkgs; };

  desktopLibs = with pkgs; [
    alsa-lib
    udev
    libGL
    vulkan-loader
    wayland
    libxkbcommon
    libX11
    libXcursor
    libXi
    libXrandr
    libXrender
    libxcb
    libgbm
    libdrm
    fontconfig
    freetype
  ];
in
{
  imports = [
    ./nix/devenv/spacetimedb.nix
    ./nix/devenv/spacetimedb-publish.nix
  ];

  # Use the devenv flake's prebuilt task runner instead of the tasks module's
  # fetch-from-GitHub bootstrap, which can yield an invalid source path during
  # pure flake evaluation. The package comes from the same pinned revision.
  task.package = lib.mkIf (inputs ? devenv) (
    lib.mkForce inputs.devenv.packages.${pkgs.stdenv.hostPlatform.system}.devenv-tasks
  );

  devenv.root = lib.mkOverride 500 ".";
  devenv.dotfile = lib.mkOverride 500 "/tmp/slander-devenv";
  devenv.runtime = lib.mkOverride 500 "/tmp/slander-devenv-runtime";
  devenv.tmpdir = lib.mkOverride 500 "/tmp";

  packages = [
    rust
    pkgs.pkg-config
    pkgs.openssl
    pkgs.gcc
  ]
  ++ desktopLibs;

  services.spacetimedb.enable = true;
  services.spacetimedb.publish.enable = true;

  env = {
    RUST_BACKTRACE = "1";
    RUST_LOG = "info";
    # winit and wgpu dlopen the desktop libraries at runtime instead of linking
    # them, so they must be on the loader path when running the unwrapped Cargo
    # binary. Without this the Wayland backend panics with XKBNotFound.
    LD_LIBRARY_PATH = lib.makeLibraryPath desktopLibs;
  };

  enterShell = ''
    echo ""
    echo "  SLANDER // LAN NIGHT"
    echo "  Rust $(rustc --version | cut -d' ' -f2)  |  Bevy 0.16  |  SpacetimeDB 2.17.0"
    echo ""
    echo "  devenv up               start SpacetimeDB + watch/publish server changes"
    echo "  publish                 one-shot republish and refresh the client bindings"
    echo "  cargo run -p lan-night  start the game"
    echo "  web                     build the browser bundle into web/"
    echo ""
  '';

  scripts.lan.exec = ''
    set -euo pipefail
    cargo run -p lan-night
  '';

  scripts.web.exec = ''
    set -euo pipefail
    ./scripts/build-web.sh
  '';
}
