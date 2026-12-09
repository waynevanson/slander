# Slander

A top-down LAN night simulator built with [Bevy](https://bevyengine.org/) and
[SpacetimeDB](https://spacetimedb.com/).

![Slander title screen](docs/title-screen.png)

![Host setup in the loungeroom](docs/host-prep.png)

![Gaming round at the LAN desks](docs/round-screen.png)

The host slow-cooks a massaman beef curry, drags a table into the loungeroom,
plugs in the powerboards, and sets up their rig before the crew arrives. The
guests filter in one by one. One person never shows. One person turns up
halfway through the night. Between keyboard-combo rounds there is beer,
dodgeball, curry, and the phrase `NEK PLEK` at a volume that concerns the
neighbours.

The game is offline-first: it runs without a database and mirrors the night to
SpacetimeDB when a server is reachable.

**Play in the browser:** <https://waynevanson.github.io/slander/>. The web build
needs a keyboard and a browser with WebGL2.

## Requirements

- Nix with flakes enabled, **or** Rust 1.97.1 plus the system dependencies for
  Bevy.
- direnv (recommended).
- Linux, macOS, or Windows for the game binary. The Nix package and NixOS server
  module target Linux.
- Any recent Chrome, Firefox, or Safari with WebGL2 for the browser build.

## Quick start with Nix, devenv, and direnv

```bash
direnv allow    # or: nix develop
devenv up       # starts SpacetimeDB and watches server/ for changes
```

`devenv up` starts the local SpacetimeDB node from the
`services.spacetimedb` devenv module, then starts a long-running
`spacetime dev` process once `spacetime server ping` succeeds. The watcher is
scoped to the module (`--module-path server --server-only --no-config`), so
editing anything under `server/` rebuilds, republishes, and regenerates the
client bindings without watching the game client. In another terminal (the
direnv shell is already active):

```bash
cargo run -p lan-night
```

`publish` is a one-shot manual republish for when the watcher is stopped. It
rebuilds the `server/` module, deploys it, regenerates the checked-in Rust
bindings in `game/src/module_bindings/`, and runs `cargo fmt` on them. It
requires the node to already be running. The same operations are available
outside the devenv shell as `./scripts/publish.sh`. The game uses
`SPACETIMEDB_HOST` (default `http://127.0.0.1:3000`) and
`SPACETIMEDB_DB_NAME` (default `lan-night`).

The dev watcher regenerates bindings without running the formatter; run
`cargo fmt --all` before committing binding changes.

## Browser build and GitHub Pages

`scripts/build-web.sh` compiles the client to `wasm32-unknown-unknown`, installs
the matching `wasm-bindgen-cli` if needed, and stages a static bundle in `web/`:

```bash
./scripts/build-web.sh
python3 -m http.server -d web 8080
# open http://localhost:8080
```

The bundle must be served over HTTP; opening `web/index.html` from disk will not
load the wasm module. The script reads the required wasm-bindgen version from
`Cargo.lock`, so the CLI and crate never drift.

The `pages` workflow builds the same bundle and deploys it to GitHub Pages on
every push to `main`, and can be run manually from the Actions tab. Enable this
once in the repository settings: **Settings → Pages → Build and deployment →
Source: GitHub Actions**. The site is published at
<https://waynevanson.github.io/slander/>.

In the browser the database defaults to `http://127.0.0.1:3000` (offline play if
it is not reachable). Point a web build at another database with query
parameters:

```
https://waynevanson.github.io/slander/?db_host=wss://db.example.com&db_name=lan-night
```

Browsers block mixed content, so an HTTPS page must use `https://` or `wss://`
for `db_host`.

If you do not start SpacetimeDB, the game still starts and the HUD shows
`DB OFFLINE`. No network connection is required for the single-machine story.

The dev shell is defined by `devenv.nix` and exposed through the flake. direnv
loads that devenv-generated shell via `use flake`. The SpacetimeDB node is a
devenv process (`devenv up`), and publishing is a long-running `spacetime dev`
process that depends on the node's readiness probe and watches only the module
directory: one node can host many databases, so redeploying a module never
restarts the node. Set `services.spacetimedb.publish.autoStart = false` to leave
the watcher stopped and start it from the `devenv up` TUI instead.

## Nix

```bash
nix build .#game
./result/bin/lan-night

nix build .#spacetime
nix run .#spacetime -- --version

# Start a standalone database from the flake
nix run .#spacetime -- start --data-dir ./.spacetime/data --listen-addr 0.0.0.0:3000 --non-interactive
```

The flake packages SpacetimeDB **2.17.0 directly from the upstream
`clockworklabs/SpacetimeDB` GitHub release**, including both the `spacetime` CLI
and `spacetimedb-standalone` binary. It does not depend on the older SpacetimeDB
in nixpkgs.

### Host the database on NixOS

```nix
{
  inputs.slander.url = "github:waynevanson/slander";

  outputs = { nixpkgs, slander, ... }: {
    nixosConfigurations.lan-box = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        slander.nixosModules.default
        {
          services.spacetimedb = {
            enable = true;
            listenAddress = "0.0.0.0";
            port = 3000;
            openFirewall = true;
          };
        }
      ];
    };
  };
}
```

The module runs `spacetime start` as a systemd service under the
`spacetimedb` user, persists data in `/var/lib/spacetimedb`, and can open the
LAN port. Publish the module to that server from a dev machine:

```bash
spacetime publish lan-night \
  --module-path server \
  --server http://lan-box.local:3000 \
  --yes=all
```

Set `SPACETIMEDB_HOST` on the game clients to point at the LAN host.

## Game flow

1. **Prep**: start the 10-hour massaman curry, move the table, collect and plug
   in two powerboards, and connect the host rig. The room cannot advance until
   the curry is on and the room is ready.
2. **Arrivals**: the host greets each guest at the door. Each guest walks to a
   desk and plugs in a monitor, tower, keyboard, mouse, and headset. Someone
   never arrives. The empty chair remains.
3. **Round 1** and an early **dodgeball** break outside.
4. **Round 2**, then the **massaman beef curry** meal and beer.
5. The **late guest** arrives with a monitor under one arm and sets up at the
   spare desk.
6. **Rounds 3, 4, and 5**, with beer breaks and dodgeball talk. During one
   round the whole room screams **NEK PLEK**.
7. **Pack-up** and the final scoreboard.

The crew size `N` includes the person who flakes. `N - 2` characters walk in
over the night (on-time guests plus the late guest), and the host makes up the
last attendee. Every character has a different procedural hairstyle, a
directional emoji-style face, and a visible facing direction.

The player chooses any member of the crew (the host or an on-time guest) and a
crew size of 4-8 on the title screen. Picking the **Host** gives you the
interactive setup. Picking a **Guest** shows the host's setup from the sideline
and drops you into the early arrivals with your rig already at your desk. The
late guest and the no-show cannot be selected.

SpacetimeDB writes are queued while the database is offline and retried; the
game never blocks on the database. The title screen and HUD both show whether
the connection is live, connecting, or offline.

## Controls

| Context          | Input                                                  |
| ---------------- | ------------------------------------------------------ |
| Title            | Left/Right crew size, Up/Down character, Enter start   |
| Around the house | WASD or arrows to move, E to interact                  |
| Arrivals         | Walk near the door and press E to greet                |
| Gaming           | Type the displayed key combo before the timer runs out |
| Dodgeball        | WASD move, Space throw, Enter head inside              |
| Breaks           | Space/Enter continue                                   |
| Results          | Enter another night, Esc quit                          |

Winning a round is based on total combo score across the room. The live
scoreboard is shown in the HUD, and the final champion is the highest total
across all five rounds.

## Project layout

```
game/                     Bevy client (desktop and wasm)
  src/game.rs             story state machine, rounds, scoring
  src/world.rs            procedural top-down room, characters, animation
  src/ui.rs               HUD and title/results screens
  src/net.rs              offline-first SpacetimeDB bridge
  src/module_bindings/    generated SpacetimeDB Rust client bindings
server/                   SpacetimeDB module (Rust, cdylib/wasm)
web/                      static browser shell (index.html, styles.css, pkg/)
nix/                      game package, upstream SpacetimeDB package, NixOS module
nix/devenv/               SpacetimeDB node service + publish devenv modules
scripts/                  publish, run, and web-build helpers
devenv.nix                devenv shell; imports the SpacetimeDB services
flake.nix                 packages, apps, shell, NixOS module
```

### Database tables

- `night`: session metadata and current phase.
- `attendee`: roster, roles (host/guest/late/no-show), total scores.
- `round_result`: one row for every player's score in every round.
- `story_event`: story beats such as the curry, dodgeball, the late arrival,
  and `NEK PLEK`.

Reducers cover session creation, roster registration, phase changes, story
logging, round scores, NEK PLEK, and closing the night.

## Cross-platform builds

The client has no platform-specific game code. The CI workflow builds the game
on Ubuntu, macOS, and Windows, checks the SpacetimeDB module against
`wasm32-unknown-unknown`, and checks the browser client against the same target.
The `pages` workflow publishes the browser build.

Local release binary:

```bash
cargo build --release -p lan-night
```

Local browser bundle:

```bash
./scripts/build-web.sh
```

For Linux system dependencies outside the Nix shell, install the development
packages for ALSA, udev, Wayland/X11, Vulkan/OpenGL, fontconfig, and freetype
(the CI workflow lists the Ubuntu packages).

## Verification

```bash
cargo fmt --all -- --check
cargo clippy -p lan-night --all-targets -- -D warnings
cargo test -p lan-night
cargo check -p lan-night --target wasm32-unknown-unknown
cargo check -p lan-night-server --target wasm32-unknown-unknown
nix flake check --all-systems --no-build
```

The SpacetimeDB service and module watcher can be checked together:

```bash
devenv up &   # starts the node, then watches server/ and publishes changes
# wait for the publish process to report "Published successfully!"
touch server/src/lib.rs   # triggers "File change detected, rebuilding..."
spacetime describe lan-night --server http://127.0.0.1:3000
```

The game includes two headless verification hooks used by the test tooling:

```bash
SLANDER_AUTOSTART=1 SLANDER_SCREENSHOT=/tmp/slander.png cargo run -p lan-night
```

`SLANDER_AUTOSTART` skips the title screen and begins the host night.
`SLANDER_SCREENSHOT` captures Bevy's framebuffer to the given path after a few
frames. They are inert when the environment variables are unset.

## Licensing

The game code is MIT licensed. SpacetimeDB is distributed by Clockwork Labs
under the Business Source License 1.1; the Nix package metadata records that
license. Consult the upstream repository before redistributing the server
binary.
