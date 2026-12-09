{
  pkgs,
  lib,
  ...
}:

# devenv is evaluated in the pure Nix store, so its automatic PWD detection is
# empty. Keep the working root relative to the shell's cwd and put mutable
# runtime/cache state under /tmp so `nix develop` and direnv stay pure.
#
# The shell is intentionally independent of devenv's process-manager bootstrap;
# the SpacetimeDB server lives in scripts/dev-db.sh instead.
let
  rust = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
  spacetime = pkgs.callPackage ./nix/spacetimedb.nix { };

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
  devenv.root = ".";
  devenv.dotfile = "/tmp/slander-devenv";
  devenv.runtime = "/tmp/slander-devenv-runtime";
  devenv.tmpdir = "/tmp";
  devenv.cli.version = "2.1.2";
  devenv.flakesIntegration = lib.mkForce false;

  packages = [
    rust
    pkgs.pkg-config
    pkgs.openssl
    pkgs.binaryen
    pkgs.gcc
    spacetime
  ]
  ++ desktopLibs;

  env = {
    RUST_BACKTRACE = "1";
    RUST_LOG = "info";
    SPACETIMEDB_HOST = "http://127.0.0.1:3000";
    SPACETIMEDB_DB_NAME = "lan-night";
  };

  enterShell = ''
    echo ""
    echo "  SLANDER // LAN NIGHT"
    echo "  Rust $(rustc --version | cut -d' ' -f2)  |  Bevy 0.16  |  SpacetimeDB 2.17.0"
    echo ""
    echo "  ./scripts/dev-db.sh    start the local SpacetimeDB server"
    echo "  ./scripts/publish.sh   publish the module and refresh bindings"
    echo "  cargo run -p lan-night start the game"
    echo ""
  '';

  scripts.db.exec = ''
    set -euo pipefail
    mkdir -p .spacetime/data
    exec spacetime start --listen-addr 127.0.0.1:3000 --data-dir .spacetime/data --non-interactive
  '';

  scripts.publish.exec = ''
    set -euo pipefail
    ./scripts/publish.sh
  '';

  scripts.lan.exec = ''
    set -euo pipefail
    cargo run -p lan-night
  '';
}
