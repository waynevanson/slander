{ pkgs }:

# In pure evaluation fenix needs the hash of the Rust release manifest rather
# than the hash of the toolchain file. This is the SHA-256 of
# https://static.rust-lang.org/dist/channel-rust-<channel>.toml, where the
# channel is the one in rust-toolchain.toml. Refresh it whenever that changes.
pkgs.fenix.fromToolchainFile {
  file = ../rust-toolchain.toml;
  sha256 = "sha256-A1abGIbOtcBSdrUMhDGrER3pRM1hQP4fp9gh3Y4PKc8=";
}
