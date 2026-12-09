{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.services.spacetimedb;
in
{
  options.services.spacetimedb = {
    enable = lib.mkEnableOption "the SpacetimeDB standalone server for LAN nights";

    package = lib.mkOption {
      type = lib.types.package;
      default = pkgs.callPackage ./spacetimedb.nix { };
      defaultText = lib.literalExpression "pkgs.callPackage ./spacetimedb.nix { }";
      description = "The SpacetimeDB package containing the `spacetime` CLI and server.";
    };

    listenAddress = lib.mkOption {
      type = lib.types.str;
      default = "0.0.0.0";
      description = "Address the SpacetimeDB server listens on.";
    };

    port = lib.mkOption {
      type = lib.types.port;
      default = 3000;
      description = "Port the SpacetimeDB server listens on.";
    };

    dataDir = lib.mkOption {
      type = lib.types.path;
      default = "/var/lib/spacetimedb";
      description = "Persistent SpacetimeDB data directory.";
    };

    openFirewall = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = "Open the SpacetimeDB port in the NixOS firewall for LAN clients.";
    };

    extraArgs = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      description = "Extra arguments passed to `spacetime start`.";
    };
  };

  config = lib.mkIf cfg.enable {
    users.groups.spacetimedb = { };
    users.users.spacetimedb = {
      isSystemUser = true;
      group = "spacetimedb";
      home = cfg.dataDir;
      description = "SpacetimeDB server";
    };

    systemd.tmpfiles.rules = [
      "d ${cfg.dataDir} 0750 spacetimedb spacetimedb -"
    ];

    systemd.services.spacetimedb = {
      description = "SpacetimeDB standalone server";
      wantedBy = [ "multi-user.target" ];
      wants = [ "network-online.target" ];
      after = [
        "network.target"
        "network-online.target"
      ];

      environment = {
        HOME = cfg.dataDir;
        RUST_LOG = "info";
      };

      serviceConfig = {
        Type = "simple";
        User = "spacetimedb";
        Group = "spacetimedb";
        WorkingDirectory = cfg.dataDir;
        ExecStart = lib.escapeShellArgs (
          [
            "${cfg.package}/bin/spacetime"
            "start"
            "--listen-addr"
            "${cfg.listenAddress}:${toString cfg.port}"
            "--data-dir"
            cfg.dataDir
            "--non-interactive"
          ]
          ++ cfg.extraArgs
        );
        Restart = "on-failure";
        RestartSec = 5;
        LimitNOFILE = 1048576;
        NoNewPrivileges = true;
        PrivateTmp = true;
        ProtectHome = true;
        ProtectSystem = "strict";
        ReadWritePaths = [ cfg.dataDir ];
      };
    };

    networking.firewall.allowedTCPPorts = lib.optional cfg.openFirewall cfg.port;
  };
}
