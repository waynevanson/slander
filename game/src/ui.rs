use bevy::prelude::*;

use crate::game::{LanNight, Role, Scene};
use crate::net::{DbStatus, LanDb};

#[derive(Component)]
pub struct MenuRoot;

#[derive(Component)]
pub struct HudChrome;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum HudText {
    TopLeft,
    TopRight,
    Banner,
    Focus,
    Leaderboard,
    Dialogue,
    Controls,
    Menu,
}

fn text_bundle(text: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font_size: size,
            ..default()
        },
        TextColor(color),
        TextShadow {
            offset: Vec2::new(2.0, 2.0),
            color: Color::srgba(0.0, 0.0, 0.0, 0.75),
        },
    )
}

pub fn setup_ui(mut commands: Commands) {
    commands
        .spawn((
            HudChrome,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(16.0),
                left: Val::Px(18.0),
                padding: UiRect::all(Val::Px(10.0)),
                flex_direction: FlexDirection::Column,
                max_width: Val::Px(520.0),
                ..default()
            },
            Visibility::Inherited,
            BackgroundColor(Color::srgba(0.02, 0.025, 0.035, 0.78)),
        ))
        .with_children(|parent| {
            parent.spawn((
                text_bundle("", 17.0, Color::srgb(0.95, 0.83, 0.61)),
                HudText::TopLeft,
            ));
        });

    commands
        .spawn((
            HudChrome,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(16.0),
                right: Val::Px(18.0),
                padding: UiRect::all(Val::Px(10.0)),
                max_width: Val::Px(440.0),
                ..default()
            },
            Visibility::Inherited,
            BackgroundColor(Color::srgba(0.02, 0.025, 0.035, 0.78)),
        ))
        .with_children(|parent| {
            parent.spawn((
                text_bundle("", 14.0, Color::srgb(0.72, 0.84, 0.90)),
                TextLayout::new_with_justify(JustifyText::Right),
                HudText::TopRight,
            ));
        });

    commands.spawn((
        HudChrome,
        text_bundle("", 44.0, Color::srgb(1.0, 0.80, 0.37)),
        TextLayout::new_with_justify(JustifyText::Center),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(96.0),
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            ..default()
        },
        Visibility::Inherited,
        HudText::Banner,
    ));

    commands.spawn((
        HudChrome,
        text_bundle("", 26.0, Color::srgb(0.93, 0.94, 0.90)),
        TextLayout::new_with_justify(JustifyText::Center),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(260.0),
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            ..default()
        },
        Visibility::Inherited,
        HudText::Focus,
    ));

    commands.spawn((
        HudChrome,
        text_bundle("", 16.0, Color::srgb(0.76, 0.88, 0.84)),
        TextLayout::new_with_justify(JustifyText::Center),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(305.0),
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            ..default()
        },
        Visibility::Inherited,
        HudText::Leaderboard,
    ));

    commands
        .spawn((
            HudChrome,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(16.0),
                left: Val::Px(18.0),
                right: Val::Px(18.0),
                padding: UiRect::all(Val::Px(14.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                ..default()
            },
            Visibility::Inherited,
            BackgroundColor(Color::srgba(0.015, 0.02, 0.03, 0.88)),
        ))
        .with_children(|parent| {
            parent.spawn((
                text_bundle("", 16.0, Color::srgb(0.93, 0.9, 0.82)),
                HudText::Dialogue,
            ));
            parent.spawn((
                text_bundle("", 12.0, Color::srgb(0.55, 0.69, 0.72)),
                HudText::Controls,
            ));
        });

    commands
        .spawn((
            MenuRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(Val::Px(32.0)),
                ..default()
            },
            Visibility::Inherited,
            BackgroundColor(Color::srgba(0.005, 0.008, 0.015, 0.58)),
        ))
        .with_children(|parent| {
            parent.spawn((
                Node {
                    padding: UiRect::all(Val::Px(26.0)),
                    max_width: Val::Px(980.0),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.012, 0.016, 0.026, 0.88)),
                BorderColor(Color::srgba(0.86, 0.66, 0.31, 0.24)),
                BorderRadius::all(Val::Px(14.0)),
                text_bundle("", 17.0, Color::srgb(0.94, 0.9, 0.81)),
                TextLayout::new_with_justify(JustifyText::Center),
                HudText::Menu,
            ));
        });
}

pub fn update_ui(
    game: Res<LanNight>,
    db: Res<LanDb>,
    mut menu: Query<&mut Visibility, With<MenuRoot>>,
    mut hud: Query<&mut Visibility, (With<HudChrome>, Without<MenuRoot>)>,
    mut texts: Query<(&HudText, &mut Text, &mut TextColor)>,
) {
    let menu_open = matches!(game.scene, Scene::Title | Scene::Results);
    for mut visibility in &mut menu {
        *visibility = if menu_open {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for mut visibility in &mut hud {
        *visibility = if menu_open {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }

    for (kind, mut text, mut color) in &mut texts {
        match kind {
            HudText::Menu => {
                let body = if game.scene == Scene::Title {
                    game.title_text()
                } else {
                    game.results_text()
                };
                let save = if db.status == DbStatus::Online {
                    db.db_name.clone()
                } else {
                    db.reconnect_hint()
                };
                **text = format!("{body}\n\nSAVE / {} / {save}", db.status.label());
                color.0 = if game.scene == Scene::Title {
                    Color::srgb(0.94, 0.9, 0.81)
                } else {
                    Color::srgb(1.0, 0.82, 0.43)
                };
            }
            HudText::TopLeft => {
                let detail = if game.scene == Scene::Prep {
                    format!("\n{}", game.prep_task_label())
                } else {
                    String::new()
                };
                **text = format!(
                    "SLANDER // {}{}\n{}: {}",
                    game.scene.label(),
                    detail,
                    game.role.label(),
                    game.player_name()
                );
            }
            HudText::TopRight => {
                **text = format!(
                    "{}  |  BEERS {}\n{}",
                    db.status.label(),
                    game.beers,
                    game.round_lead_line(),
                );
                color.0 = match db.status {
                    DbStatus::Online => Color::srgb(0.64, 0.92, 0.72),
                    DbStatus::Connecting => Color::srgb(0.95, 0.78, 0.38),
                    DbStatus::Offline => Color::srgb(0.95, 0.58, 0.48),
                };
            }
            HudText::Banner => {
                **text = game.callout.clone();
                color.0 = if game.callout.contains("NEK PLEK") {
                    Color::srgb(1.0, 0.36, 0.24)
                } else {
                    Color::srgb(1.0, 0.80, 0.37)
                };
            }
            HudText::Focus => {
                **text = focus_text(&game);
                color.0 = if game.combo_flash > 0.0 && game.scene == Scene::Round {
                    Color::srgb(0.98, 0.88, 0.48)
                } else {
                    Color::srgb(0.93, 0.94, 0.90)
                };
            }
            HudText::Leaderboard => {
                **text = game.leaderboard_text();
            }
            HudText::Dialogue => {
                **text = game.dialogue_for_ui();
            }
            HudText::Controls => {
                **text = game.controls_for_ui().to_string();
            }
        }
    }
}

fn focus_text(game: &LanNight) -> String {
    match game.scene {
        Scene::Round if game.round_playing => {
            format!("TARGET: {}", game.combo_target_text())
        }
        Scene::Round => String::new(),
        Scene::Dodgeball => format!(
            "DODGEBALL THROWS: {}   |   BEERS: {}",
            game.dodgeball_throws, game.beers
        ),
        Scene::Meal => "CURRY STATUS: RICH, SPICY, TEN HOURS".into(),
        Scene::LateArrival => format!("{} IS STILL WALKING IN", game.late_name.to_uppercase()),
        Scene::Break => "BEER BREAK // DODGEBALL DEBRIEF".into(),
        Scene::Prep => {
            if game.role == Role::Host && !game.prep_complete {
                format!("TASK {}/8", game.prep_step + 1)
            } else if game.prep_complete {
                "CURRY: 10 HOURS DOWN / GUESTS INCOMING".into()
            } else {
                "HOST CAM / THE ROOM TAKES SHAPE".into()
            }
        }
        Scene::Arrivals => {
            if let Some(name) = game.active_guest_name() {
                format!("AT THE DOOR: {}", name.to_uppercase())
            } else {
                "DOORBELL WATCH".into()
            }
        }
        Scene::Packup => "EVERY CABLE HAS A HOME. EVENTUALLY.".into(),
        Scene::Title | Scene::Results => String::new(),
    }
}
