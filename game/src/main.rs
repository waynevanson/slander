mod game;
mod module_bindings;
mod net;
mod ui;
mod world;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{PresentMode, WindowResolution};

use game::LanNightPlugin;

#[derive(Resource)]
struct SmokeCapture {
    path: String,
    frames: u32,
    requested: bool,
}

fn main() {
    let mut app = App::new();
    app.insert_resource(ClearColor(Color::srgb(0.008, 0.01, 0.018)))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Slander - A LAN Night Simulator".into(),
                resolution: WindowResolution::new(1280.0, 720.0),
                present_mode: PresentMode::AutoVsync,
                resizable: true,
                canvas: Some("#slander-canvas".into()),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(LanNightPlugin);

    if std::env::var_os("SLANDER_AUTOSTART").is_some() {
        app.add_systems(Startup, autostart_night);
    }

    if let Ok(path) = std::env::var("SLANDER_SCREENSHOT") {
        app.insert_resource(SmokeCapture {
            path,
            frames: 0,
            requested: false,
        })
        .add_systems(Update, capture_smoke_screenshot);
    }

    app.run();
}

fn autostart_night(mut game: ResMut<game::LanNight>, mut db: ResMut<net::LanDb>) {
    game.start_night(&mut db);
}

/// Headless verification hook used by `scripts/smoke-render.sh`.
fn capture_smoke_screenshot(mut commands: Commands, mut capture: ResMut<SmokeCapture>) {
    capture.frames += 1;
    if capture.frames >= 30 && !capture.requested {
        capture.requested = true;
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(capture.path.clone()));
    }
}
