{
  config,
  lib,
  pkgs,
  ...
}:

# Publishing is deliberately separate from the SpacetimeDB node service: the
# node can host many databases, and a module can be republished while the node
# keeps running. This module provides a `publish` devenv script that waits for
# the node, publishes the module, and regenerates the Rust client bindings.
let
  cfg = config.services.spacetimedb.publish;
  node = config.services.spacetimedb;
  url = "http://${node.host}:${toString node.port}";
  spacetime = lib.getExe node.package;

  # wasm-opt 133 enables the compact-imports proposal when passed `-all`, but
  # SpacetimeDB 2.17's module inspector does not enable that proposal. Append
  # the opt-out after the caller's arguments so the module remains publishable.
  wasmOpt = pkgs.writeShellScriptBin "wasm-opt" ''
    exec ${lib.getExe' pkgs.binaryen "wasm-opt"} "$@" --disable-compact-imports
  '';
in
{
  options.services.spacetimedb.publish = {
    enable = lib.mkEnableOption "the publish devenv script";

    database = lib.mkOption {
      type = lib.types.strMatching "[a-z0-9]+(-[a-z0-9]+)*";
      default = "lan-night";
      description = "SpacetimeDB database to create or update.";
    };

    modulePath = lib.mkOption {
      type = lib.types.str;
      default = "server";
      description = "Path to the SpacetimeDB module crate, relative to the project root.";
    };

    bindingsDir = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = "game/src/module_bindings";
      description = ''
        Directory where Rust client bindings are regenerated, relative to the
        project root. Set to null to skip binding generation.
      '';
    };

    readinessTimeout = lib.mkOption {
      type = lib.types.ints.positive;
      default = 60;
      description = "Seconds to wait for the node before giving up.";
    };
  };

  config = lib.mkIf cfg.enable {
    packages = [ wasmOpt ];

    env = {
      SPACETIMEDB_DB_NAME = cfg.database;
      SPACETIMEDB_MODULE_PATH = cfg.modulePath;
      SPACETIMEDB_BINDINGS_DIR = if cfg.bindingsDir == null then "" else cfg.bindingsDir;
    };

    scripts.publish.exec = ''
      set -euo pipefail

      # `devenv up` starts the node; wait for it instead of racing it.
      deadline=$((SECONDS + ${toString cfg.readinessTimeout}))
      until ${spacetime} server ping ${lib.escapeShellArg url} >/dev/null 2>&1; do
        if [ "$SECONDS" -ge "$deadline" ]; then
          echo "SpacetimeDB is not reachable at ${url}." >&2
          echo "Run 'devenv up' in another shell, then rerun 'publish'." >&2
          exit 1
        fi
        sleep 1
      done

      ${spacetime} publish ${lib.escapeShellArg cfg.database} \
        --module-path ${lib.escapeShellArg cfg.modulePath} \
        --server ${lib.escapeShellArg url} \
        --yes=all

      ${lib.optionalString (cfg.bindingsDir != null) ''
        ${spacetime} generate \
          --lang rust \
          --module-path ${lib.escapeShellArg cfg.modulePath} \
          --out-dir ${lib.escapeShellArg cfg.bindingsDir} \
          --yes

        # The generator's raw output is not rustfmt-stable between toolchains.
        cargo fmt --all
      ''}
      echo "Published ${cfg.database}."
    '';
  };
}
