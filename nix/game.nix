{
  lib,
  stdenv,
  rustPlatform,
  pkg-config,
  makeWrapper,
  alsa-lib,
  udev,
  libGL,
  vulkan-loader,
  wayland,
  libxkbcommon,
  libX11,
  libXcursor,
  libXi,
  libXrandr,
  libXrender,
  libxcb,
  libgbm,
  libdrm,
  fontconfig,
  freetype,
  openssl,
}:

let
  runtimeLibs = [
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

  src = lib.cleanSourceWith {
    src = ../.;
    filter =
      path: type:
      let
        name = baseNameOf (toString path);
      in
      !builtins.elem name [
        "target"
        ".spacetime"
        ".direnv"
        "result"
      ]
      && lib.cleanSourceFilter path type;
  };
in
rustPlatform.buildRustPackage {
  pname = "lan-night";
  version = "0.1.0";

  inherit src;

  cargoLock.lockFile = ../Cargo.lock;
  cargoBuildFlags = [
    "--package"
    "lan-night"
  ];

  nativeBuildInputs = [
    pkg-config
    makeWrapper
  ];

  buildInputs = [
    openssl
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

  doCheck = false;

  postFixup = ''
    wrapProgram "$out/bin/lan-night" \
      --prefix LD_LIBRARY_PATH : "${lib.makeLibraryPath runtimeLibs}"
  '';

  meta = {
    description = "Slander, a top-down LAN night simulator";
    homepage = "https://github.com/waynevanson/slander";
    license = lib.licenses.mit;
    platforms = lib.platforms.linux;
    mainProgram = "lan-night";
  };
}
