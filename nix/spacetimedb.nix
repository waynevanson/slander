{
  lib,
  stdenv,
  fetchurl,
  autoPatchelfHook,
  zlib,
}:

let
  version = "2.17.0";

  sources = {
    x86_64-linux = {
      url = "https://github.com/clockworklabs/SpacetimeDB/releases/download/v${version}/spacetime-x86_64-unknown-linux-gnu.tar.gz";
      hash = "sha256-vWSAj69IeqDe63pmeuFUro83DwlzmuyMki9A+vT/TMI=";
    };
    aarch64-linux = {
      url = "https://github.com/clockworklabs/SpacetimeDB/releases/download/v${version}/spacetime-aarch64-unknown-linux-gnu.tar.gz";
      hash = "sha256-R30/KYVfxNjH8qngH+9eSPfuK6GgOxlBE8EZJ2fTNzU=";
    };
  };

  source =
    sources.${stdenv.hostPlatform.system}
      or (throw "SpacetimeDB ${version} is not packaged for ${stdenv.hostPlatform.system}");
in
stdenv.mkDerivation {
  pname = "spacetimedb";
  inherit version;

  src = fetchurl source;
  sourceRoot = ".";

  nativeBuildInputs = [ autoPatchelfHook ];
  buildInputs = [
    zlib
    stdenv.cc.cc.lib
  ];

  dontConfigure = true;
  dontBuild = true;

  installPhase = ''
    runHook preInstall
    install -Dm755 spacetimedb-cli "$out/bin/spacetime"
    install -Dm755 spacetimedb-standalone "$out/bin/spacetimedb-standalone"
    runHook postInstall
  '';

  meta = {
    description = "SpacetimeDB CLI and standalone server, installed from the upstream release";
    homepage = "https://spacetimedb.com";
    license = lib.licenses.bsl11;
    sourceProvenance = [ lib.sourceTypes.binaryNativeCode ];
    platforms = builtins.attrNames sources;
    mainProgram = "spacetime";
  };
}
