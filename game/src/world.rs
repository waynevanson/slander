use bevy::prelude::*;

use crate::game::{
    ArrivalStage, BOARD_SHELF, BOARD_SOCKET_1, BOARD_SOCKET_2, CURRY_POS, DOOR_POS, Facing, Hair,
    LanNight, MAX_CREW, MEETING_POS, MIN_CREW, ROOM_MAX_X, ROOM_MAX_Y, ROOM_MIN_X, ROOM_MIN_Y,
    Role, Scene, TABLE_TARGET, desk_x, gathering_pos, seat_pos, yard_pos,
};

const ROOM_TOP: f32 = 306.0;

#[derive(Resource, Clone)]
pub struct Art {
    square: Handle<Mesh>,
    circle: Handle<Mesh>,
}

#[derive(Component)]
pub struct Character(pub usize);

#[derive(Component)]
pub struct FacePart {
    facing: Facing,
}

#[derive(Component)]
pub struct TapHand {
    member: usize,
    base_x: f32,
    phase: f32,
}

#[derive(Component)]
pub struct Headphones {
    member: usize,
}

#[derive(Component)]
pub struct LayerRoot {
    outdoor: bool,
}

#[derive(Clone, Copy)]
enum RoomPropKind {
    BoardPickup(usize),
    BoardSocket(usize),
    Beer,
    CurryBowls,
    Steam,
}

#[derive(Component)]
pub struct RoomProp(RoomPropKind);

#[derive(Component)]
pub struct PrepMarker;

#[derive(Component)]
pub struct TableProp;

#[derive(Component)]
pub struct Equipment(usize);

#[derive(Component)]
pub struct SteamWisp {
    phase: f32,
}

#[derive(Component)]
pub struct SelectionRing;

#[derive(Component)]
pub struct Ball {
    velocity: Vec2,
    life: f32,
}

fn rect(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    materials: &mut Assets<ColorMaterial>,
    color: Color,
    pos: Vec2,
    size: Vec2,
    z: f32,
) -> Entity {
    parent
        .spawn((
            Mesh2d(art.square.clone()),
            MeshMaterial2d(materials.add(color)),
            Transform {
                translation: pos.extend(z),
                scale: size.extend(1.0),
                ..default()
            },
        ))
        .id()
}

#[allow(clippy::too_many_arguments)]
fn rect_rot(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    materials: &mut Assets<ColorMaterial>,
    color: Color,
    pos: Vec2,
    size: Vec2,
    z: f32,
    rotation: f32,
) -> Entity {
    parent
        .spawn((
            Mesh2d(art.square.clone()),
            MeshMaterial2d(materials.add(color)),
            Transform {
                translation: pos.extend(z),
                rotation: Quat::from_rotation_z(rotation),
                scale: size.extend(1.0),
            },
        ))
        .id()
}

fn circle(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    materials: &mut Assets<ColorMaterial>,
    color: Color,
    pos: Vec2,
    diameter: f32,
    z: f32,
) -> Entity {
    parent
        .spawn((
            Mesh2d(art.circle.clone()),
            MeshMaterial2d(materials.add(color)),
            Transform {
                translation: pos.extend(z),
                scale: Vec2::splat(diameter).extend(1.0),
                ..default()
            },
        ))
        .id()
}

fn ellipse(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    materials: &mut Assets<ColorMaterial>,
    color: Color,
    pos: Vec2,
    size: Vec2,
    z: f32,
) -> Entity {
    parent
        .spawn((
            Mesh2d(art.circle.clone()),
            MeshMaterial2d(materials.add(color)),
            Transform {
                translation: pos.extend(z),
                scale: size.extend(1.0),
                ..default()
            },
        ))
        .id()
}

fn text2d(
    parent: &mut ChildSpawnerCommands,
    text: impl Into<String>,
    pos: Vec2,
    size: f32,
    color: Color,
    z: f32,
) {
    parent.spawn((
        Text2d::new(text),
        TextFont {
            font_size: size,
            ..default()
        },
        TextColor(color),
        TextLayout::new_with_justify(JustifyText::Center),
        Transform::from_xyz(pos.x, pos.y, z),
    ));
}

pub fn setup_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    game: Res<LanNight>,
) {
    commands.spawn(Camera2d);

    let art = Art {
        square: meshes.add(Rectangle::new(1.0, 1.0)),
        circle: meshes.add(Circle::new(0.5)),
    };
    commands.insert_resource(art.clone());

    let indoor = commands
        .spawn((
            LayerRoot { outdoor: false },
            Transform::default(),
            Visibility::Inherited,
        ))
        .id();

    commands.entity(indoor).with_children(|parent| {
        spawn_house_shell(parent, &art, &mut materials);
    });
    commands.entity(indoor).with_children(|parent| {
        spawn_furniture(parent, &art, &mut materials);
        spawn_room_props(parent, &art, &mut materials);
        for index in 0..MAX_CREW as usize {
            parent
                .spawn((Equipment(index), Transform::default(), Visibility::Hidden))
                .with_children(|equipment| {
                    spawn_desk_equipment(equipment, &art, &mut materials, index);
                });
        }
        parent
            .spawn((
                TableProp,
                Transform::from_xyz(TABLE_TARGET.x, TABLE_TARGET.y, 1.0),
                Visibility::Inherited,
            ))
            .with_children(|table| {
                rect(
                    table,
                    &art,
                    &mut materials,
                    Color::srgb(0.26, 0.14, 0.07),
                    Vec2::new(0.0, -40.0),
                    Vec2::new(180.0, 10.0),
                    0.9,
                );
                rect(
                    table,
                    &art,
                    &mut materials,
                    Color::srgb(0.36, 0.22, 0.11),
                    Vec2::new(0.0, 0.0),
                    Vec2::new(204.0, 94.0),
                    1.0,
                );
                rect(
                    table,
                    &art,
                    &mut materials,
                    Color::srgb(0.49, 0.31, 0.16),
                    Vec2::new(0.0, 4.0),
                    Vec2::new(190.0, 78.0),
                    1.1,
                );
                rect(
                    table,
                    &art,
                    &mut materials,
                    Color::srgb(0.15, 0.08, 0.04),
                    Vec2::new(-78.0, -40.0),
                    Vec2::new(12.0, 68.0),
                    0.95,
                );
                rect(
                    table,
                    &art,
                    &mut materials,
                    Color::srgb(0.15, 0.08, 0.04),
                    Vec2::new(78.0, -40.0),
                    Vec2::new(12.0, 68.0),
                    0.95,
                );
            });
        parent
            .spawn((
                PrepMarker,
                Transform::from_xyz(0.0, 0.0, 20.0),
                Visibility::Hidden,
            ))
            .with_children(|marker| {
                circle(
                    marker,
                    &art,
                    &mut materials,
                    Color::srgba(0.98, 0.72, 0.23, 0.12),
                    Vec2::ZERO,
                    104.0,
                    20.0,
                );
                circle(
                    marker,
                    &art,
                    &mut materials,
                    Color::srgba(0.98, 0.72, 0.23, 0.92),
                    Vec2::ZERO,
                    26.0,
                    20.1,
                );
                circle(
                    marker,
                    &art,
                    &mut materials,
                    Color::srgba(0.16, 0.10, 0.04, 0.92),
                    Vec2::ZERO,
                    13.0,
                    20.2,
                );
            });
    });

    let outdoor = commands
        .spawn((
            LayerRoot { outdoor: true },
            Transform::default(),
            Visibility::Hidden,
        ))
        .id();
    commands.entity(outdoor).with_children(|parent| {
        spawn_backyard(parent, &art, &mut materials);
    });

    spawn_characters(&mut commands, &art, &mut materials, &game);

    commands
        .spawn((
            SelectionRing,
            Transform::from_xyz(0.0, 0.0, 2.0),
            Visibility::Hidden,
        ))
        .with_children(|parent| {
            circle(
                parent,
                &art,
                &mut materials,
                Color::srgba(0.98, 0.72, 0.23, 0.12),
                Vec2::ZERO,
                96.0,
                2.0,
            );
            circle(
                parent,
                &art,
                &mut materials,
                Color::srgba(0.98, 0.72, 0.23, 0.9),
                Vec2::ZERO,
                74.0,
                2.1,
            );
            circle(
                parent,
                &art,
                &mut materials,
                Color::srgba(0.09, 0.07, 0.05, 0.95),
                Vec2::ZERO,
                62.0,
                2.2,
            );
        });
}

fn spawn_house_shell(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    materials: &mut Assets<ColorMaterial>,
) {
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.02, 0.025, 0.04),
        Vec2::ZERO,
        Vec2::new(1280.0, 720.0),
        -40.0,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.13, 0.09, 0.065),
        Vec2::new(0.0, 4.0),
        Vec2::new(1100.0, 590.0),
        -20.0,
    );

    let planks = [
        Color::srgb(0.21, 0.14, 0.09),
        Color::srgb(0.185, 0.125, 0.08),
        Color::srgb(0.235, 0.16, 0.10),
    ];
    for row in 0..16 {
        let y = -260.0 + row as f32 * 36.0;
        rect(
            parent,
            art,
            materials,
            planks[row % 3],
            Vec2::new(0.0, y),
            Vec2::new(1080.0, 35.0),
            -19.0,
        );
        let offset = if row % 2 == 0 { -260.0 } else { -320.0 };
        for seam in 0..7 {
            rect(
                parent,
                art,
                materials,
                Color::srgba(0.06, 0.04, 0.03, 0.38),
                Vec2::new(offset + seam as f32 * 210.0, y),
                Vec2::new(2.0, 35.0),
                -18.0,
            );
        }
    }

    rect(
        parent,
        art,
        materials,
        Color::srgb(0.085, 0.06, 0.065),
        Vec2::new(0.0, ROOM_TOP),
        Vec2::new(1130.0, 34.0),
        8.0,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.065, 0.045, 0.05),
        Vec2::new(-564.0, 0.0),
        Vec2::new(28.0, 610.0),
        8.0,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.065, 0.045, 0.05),
        Vec2::new(564.0, 0.0),
        Vec2::new(28.0, 610.0),
        8.0,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.065, 0.045, 0.05),
        Vec2::new(-304.0, -306.0),
        Vec2::new(520.0, 28.0),
        8.0,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.065, 0.045, 0.05),
        Vec2::new(304.0, -306.0),
        Vec2::new(520.0, 28.0),
        8.0,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.18, 0.12, 0.075),
        Vec2::new(0.0, 287.0),
        Vec2::new(1080.0, 6.0),
        9.0,
    );

    rect(
        parent,
        art,
        materials,
        Color::srgb(0.012, 0.01, 0.012),
        Vec2::new(0.0, -305.0),
        Vec2::new(108.0, 40.0),
        7.0,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.24, 0.16, 0.10),
        Vec2::new(0.0, -282.0),
        Vec2::new(120.0, 28.0),
        0.2,
    );
    circle(
        parent,
        art,
        materials,
        Color::srgb(0.72, 0.63, 0.42),
        Vec2::new(36.0, -302.0),
        7.0,
        8.0,
    );

    rect(
        parent,
        art,
        materials,
        Color::srgb(0.19, 0.12, 0.07),
        Vec2::new(-152.0, 282.0),
        Vec2::new(194.0, 76.0),
        8.5,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.035, 0.065, 0.12),
        Vec2::new(-152.0, 282.0),
        Vec2::new(180.0, 64.0),
        9.0,
    );
    circle(
        parent,
        art,
        materials,
        Color::srgb(0.95, 0.92, 0.73),
        Vec2::new(-190.0, 294.0),
        22.0,
        9.5,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.09, 0.12, 0.17),
        Vec2::new(-152.0, 282.0),
        Vec2::new(2.0, 64.0),
        10.0,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.09, 0.12, 0.17),
        Vec2::new(-152.0, 282.0),
        Vec2::new(180.0, 2.0),
        10.0,
    );

    rect(
        parent,
        art,
        materials,
        Color::srgb(0.10, 0.075, 0.05),
        Vec2::new(402.0, 271.0),
        Vec2::new(182.0, 56.0),
        9.0,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.69, 0.52, 0.24),
        Vec2::new(402.0, 271.0),
        Vec2::new(170.0, 44.0),
        9.2,
    );
    text2d(
        parent,
        "HOUSE RULES\nNO DAISY CHAINS\nNEK PLEK IS CANON",
        Vec2::new(402.0, 271.0),
        8.5,
        Color::srgb(0.15, 0.09, 0.04),
        9.5,
    );

    ellipse(
        parent,
        art,
        materials,
        Color::srgba(0.015, 0.075, 0.08, 0.95),
        Vec2::new(190.0, -18.0),
        Vec2::new(450.0, 272.0),
        -16.0,
    );
    ellipse(
        parent,
        art,
        materials,
        Color::srgba(0.08, 0.19, 0.18, 0.9),
        Vec2::new(190.0, -18.0),
        Vec2::new(400.0, 228.0),
        -15.0,
    );
    ellipse(
        parent,
        art,
        materials,
        Color::srgba(0.16, 0.27, 0.24, 0.5),
        Vec2::new(190.0, -18.0),
        Vec2::new(330.0, 186.0),
        -14.8,
    );

    rect(
        parent,
        art,
        materials,
        Color::srgb(0.12, 0.08, 0.055),
        Vec2::new(20.0, 296.0),
        Vec2::new(3.0, 82.0),
        9.0,
    );
    ellipse(
        parent,
        art,
        materials,
        Color::srgb(0.94, 0.72, 0.32),
        Vec2::new(20.0, 252.0),
        Vec2::new(120.0, 30.0),
        10.0,
    );
    circle(
        parent,
        art,
        materials,
        Color::srgba(1.0, 0.93, 0.72, 0.14),
        Vec2::new(20.0, 252.0),
        140.0,
        9.9,
    );

    text2d(
        parent,
        "SLANDER",
        Vec2::new(0.0, 330.0),
        12.0,
        Color::srgba(0.9, 0.72, 0.39, 0.32),
        9.8,
    );
}

fn spawn_furniture(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    materials: &mut Assets<ColorMaterial>,
) {
    // Sofa.
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.055, 0.085, 0.14),
        Vec2::new(347.0, -205.0),
        Vec2::new(232.0, 94.0),
        0.1,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.10, 0.155, 0.24),
        Vec2::new(347.0, -195.0),
        Vec2::new(208.0, 64.0),
        0.3,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.075, 0.115, 0.18),
        Vec2::new(347.0, -239.0),
        Vec2::new(232.0, 25.0),
        0.4,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.075, 0.115, 0.18),
        Vec2::new(225.0, -207.0),
        Vec2::new(25.0, 78.0),
        0.4,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.075, 0.115, 0.18),
        Vec2::new(469.0, -207.0),
        Vec2::new(25.0, 78.0),
        0.4,
    );
    text2d(
        parent,
        "LOUNGE",
        Vec2::new(347.0, -155.0),
        9.0,
        Color::srgba(0.67, 0.76, 0.87, 0.46),
        0.5,
    );

    // TV and coffee table.
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.22, 0.115, 0.06),
        Vec2::new(342.0, -74.0),
        Vec2::new(150.0, 68.0),
        0.5,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.32, 0.17, 0.09),
        Vec2::new(342.0, -74.0),
        Vec2::new(138.0, 56.0),
        0.7,
    );
    ellipse(
        parent,
        art,
        materials,
        Color::srgb(0.73, 0.63, 0.45),
        Vec2::new(316.0, -72.0),
        Vec2::new(22.0, 24.0),
        0.75,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.02, 0.02, 0.03),
        Vec2::new(512.0, -82.0),
        Vec2::new(18.0, 76.0),
        1.0,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.05, 0.17, 0.17),
        Vec2::new(512.0, -82.0),
        Vec2::new(8.0, 62.0),
        1.1,
    );

    // Kitchen.
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.095, 0.095, 0.105),
        Vec2::new(-505.0, 26.0),
        Vec2::new(100.0, 320.0),
        0.4,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.30, 0.30, 0.275),
        Vec2::new(-505.0, 166.0),
        Vec2::new(110.0, 16.0),
        0.8,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.19, 0.165, 0.13),
        Vec2::new(-505.0, 30.0),
        Vec2::new(94.0, 250.0),
        0.5,
    );
    for cabinet in 0..4 {
        rect(
            parent,
            art,
            materials,
            Color::srgb(0.145, 0.115, 0.09),
            Vec2::new(-505.0, 120.0 - cabinet as f32 * 70.0),
            Vec2::new(80.0, 58.0),
            0.6,
        );
        circle(
            parent,
            art,
            materials,
            Color::srgb(0.62, 0.50, 0.28),
            Vec2::new(-471.0, 120.0 - cabinet as f32 * 70.0),
            5.0,
            0.8,
        );
    }
    ellipse(
        parent,
        art,
        materials,
        Color::srgb(0.02, 0.02, 0.02),
        Vec2::new(-462.0, 42.0),
        Vec2::new(54.0, 46.0),
        0.9,
    );
    ellipse(
        parent,
        art,
        materials,
        Color::srgb(0.38, 0.075, 0.03),
        Vec2::new(-462.0, 49.0),
        Vec2::new(46.0, 36.0),
        1.0,
    );
    ellipse(
        parent,
        art,
        materials,
        Color::srgb(0.61, 0.20, 0.055),
        Vec2::new(-462.0, 52.0),
        Vec2::new(36.0, 25.0),
        1.1,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.28, 0.06, 0.025),
        Vec2::new(-462.0, 68.0),
        Vec2::new(48.0, 6.0),
        1.2,
    );
    text2d(
        parent,
        "10H CURRY",
        Vec2::new(-462.0, 102.0),
        9.0,
        Color::srgb(0.93, 0.68, 0.35),
        1.2,
    );

    // Wall sockets.
    for y in [-105.0, -155.0] {
        rect(
            parent,
            art,
            materials,
            Color::srgb(0.65, 0.63, 0.55),
            Vec2::new(-538.0, y),
            Vec2::new(12.0, 24.0),
            9.0,
        );
        rect(
            parent,
            art,
            materials,
            Color::srgb(0.15, 0.14, 0.125),
            Vec2::new(-538.0, y + 4.0),
            Vec2::new(3.0, 6.0),
            9.2,
        );
        rect(
            parent,
            art,
            materials,
            Color::srgb(0.15, 0.14, 0.125),
            Vec2::new(-538.0, y - 4.0),
            Vec2::new(3.0, 6.0),
            9.2,
        );
    }
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.26, 0.15, 0.075),
        Vec2::new(-466.0, -213.0),
        Vec2::new(116.0, 12.0),
        0.8,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.14, 0.08, 0.045),
        Vec2::new(-466.0, -207.0),
        Vec2::new(116.0, 4.0),
        0.9,
    );

    // Desks and chairs. Equipment arrives separately.
    for index in 0..MAX_CREW as usize {
        let x = desk_x(index);
        rect(
            parent,
            art,
            materials,
            Color::srgb(0.035, 0.025, 0.02),
            Vec2::new(x, 152.0),
            Vec2::new(58.0, 26.0),
            0.4,
        );
        rect(
            parent,
            art,
            materials,
            Color::srgb(0.11, 0.065, 0.035),
            Vec2::new(x, 168.0),
            Vec2::new(46.0, 11.0),
            0.6,
        );
        rect(
            parent,
            art,
            materials,
            Color::srgb(0.30, 0.165, 0.075),
            Vec2::new(x, 248.0),
            Vec2::new(106.0, 48.0),
            3.0,
        );
        rect(
            parent,
            art,
            materials,
            Color::srgb(0.20, 0.11, 0.05),
            Vec2::new(x, 226.0),
            Vec2::new(102.0, 7.0),
            3.1,
        );
        rect(
            parent,
            art,
            materials,
            Color::srgb(0.12, 0.07, 0.035),
            Vec2::new(x - 47.0, 211.0),
            Vec2::new(7.0, 68.0),
            2.9,
        );
        rect(
            parent,
            art,
            materials,
            Color::srgb(0.12, 0.07, 0.035),
            Vec2::new(x + 47.0, 211.0),
            Vec2::new(7.0, 68.0),
            2.9,
        );
        rect(
            parent,
            art,
            materials,
            Color::srgb(0.16, 0.09, 0.045),
            Vec2::new(x, 208.0),
            Vec2::new(94.0, 7.0),
            3.2,
        );
        text2d(
            parent,
            format!("{:02}", index + 1),
            Vec2::new(x - 45.0, 262.0),
            7.0,
            Color::srgba(0.95, 0.82, 0.62, 0.3),
            3.3,
        );
        rect_rot(
            parent,
            art,
            materials,
            Color::srgb(0.045, 0.045, 0.05),
            Vec2::new(x + 22.0, 226.0),
            Vec2::new(3.0, 43.0),
            1.5,
            0.14,
        );
        rect_rot(
            parent,
            art,
            materials,
            Color::srgb(0.045, 0.045, 0.05),
            Vec2::new(x + 10.0, 202.0),
            Vec2::new(3.0, 33.0),
            1.5,
            -0.46,
        );
        circle(
            parent,
            art,
            materials,
            Color::srgb(0.42, 0.15, 0.11),
            Vec2::new(x - 33.0, 232.0),
            10.0,
            3.4,
        );
    }
}

fn spawn_desk_equipment(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    materials: &mut Assets<ColorMaterial>,
    index: usize,
) {
    let x = desk_x(index);
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.025, 0.025, 0.035),
        Vec2::new(x, 284.0),
        Vec2::new(72.0, 46.0),
        4.0,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.24, 0.68, 0.63),
        Vec2::new(x, 284.0),
        Vec2::new(62.0, 36.0),
        4.1,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgba(0.75, 1.0, 0.96, 0.3),
        Vec2::new(x - 16.0, 292.0),
        Vec2::new(24.0, 3.0),
        4.2,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.12, 0.12, 0.135),
        Vec2::new(x, 257.0),
        Vec2::new(15.0, 10.0),
        4.1,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.105, 0.105, 0.115),
        Vec2::new(x, 251.0),
        Vec2::new(40.0, 4.0),
        4.1,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.03, 0.032, 0.04),
        Vec2::new(x + 38.0, 244.0),
        Vec2::new(26.0, 48.0),
        4.0,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.02, 0.03, 0.045),
        Vec2::new(x + 38.0, 244.0),
        Vec2::new(20.0, 40.0),
        4.1,
    );
    circle(
        parent,
        art,
        materials,
        Color::srgb(0.45, 0.88, 0.4),
        Vec2::new(x + 45.0, 258.0),
        4.0,
        4.2,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.03, 0.03, 0.04),
        Vec2::new(x, 235.0),
        Vec2::new(54.0, 10.0),
        4.2,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.08, 0.09, 0.11),
        Vec2::new(x, 235.0),
        Vec2::new(46.0, 5.0),
        4.3,
    );
    ellipse(
        parent,
        art,
        materials,
        Color::srgb(0.03, 0.03, 0.04),
        Vec2::new(x + 35.0, 234.0),
        Vec2::new(13.0, 18.0),
        4.2,
    );
    circle(
        parent,
        art,
        materials,
        Color::srgb(0.22, 0.67, 0.56),
        Vec2::new(x - 35.0, 234.0),
        3.0,
        4.4,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.09, 0.09, 0.105),
        Vec2::new(x - 38.0, 243.0),
        Vec2::new(8.0, 23.0),
        4.2,
    );
    circle(
        parent,
        art,
        materials,
        Color::srgb(0.09, 0.09, 0.105),
        Vec2::new(x - 42.0, 251.0),
        12.0,
        4.3,
    );
    circle(
        parent,
        art,
        materials,
        Color::srgb(0.23, 0.44, 0.45),
        Vec2::new(x - 42.0, 251.0),
        7.0,
        4.4,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.82, 0.79, 0.66),
        Vec2::new(x, 218.0),
        Vec2::new(56.0, 10.0),
        4.0,
    );
    for socket in 0..4 {
        circle(
            parent,
            art,
            materials,
            Color::srgb(0.19, 0.17, 0.13),
            Vec2::new(x - 19.0 + socket as f32 * 12.0, 218.0),
            4.0,
            4.1,
        );
    }
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.075, 0.075, 0.08),
        Vec2::new(x + 18.0, 198.0),
        Vec2::new(4.0, 30.0),
        1.9,
    );
}

fn spawn_room_props(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    materials: &mut Assets<ColorMaterial>,
) {
    for board in 0..2 {
        parent
            .spawn((
                RoomProp(RoomPropKind::BoardPickup(board)),
                Transform::from_xyz(BOARD_SHELF.x + board as f32 * 29.0, BOARD_SHELF.y, 1.3),
                Visibility::Hidden,
            ))
            .with_children(|board_entity| {
                rect(
                    board_entity,
                    art,
                    materials,
                    Color::srgb(0.86, 0.84, 0.72),
                    Vec2::ZERO,
                    Vec2::new(35.0, 13.0),
                    1.3,
                );
                for socket in 0..3 {
                    circle(
                        board_entity,
                        art,
                        materials,
                        Color::srgb(0.27, 0.24, 0.17),
                        Vec2::new(-10.0 + socket as f32 * 10.0, 0.0),
                        4.0,
                        1.4,
                    );
                }
            });
    }

    for board in 0..2 {
        let socket = if board == 0 {
            BOARD_SOCKET_1
        } else {
            BOARD_SOCKET_2
        };
        parent
            .spawn((
                RoomProp(RoomPropKind::BoardSocket(board)),
                Transform::from_xyz(socket.x + 26.0, socket.y, 1.5),
                Visibility::Hidden,
            ))
            .with_children(|board_entity| {
                rect(
                    board_entity,
                    art,
                    materials,
                    Color::srgb(0.88, 0.86, 0.77),
                    Vec2::ZERO,
                    Vec2::new(42.0, 14.0),
                    1.5,
                );
                for socket in 0..4 {
                    circle(
                        board_entity,
                        art,
                        materials,
                        Color::srgb(0.21, 0.21, 0.17),
                        Vec2::new(-13.0 + socket as f32 * 9.0, 0.0),
                        4.0,
                        1.6,
                    );
                }
                rect(
                    board_entity,
                    art,
                    materials,
                    Color::srgb(0.075, 0.075, 0.075),
                    Vec2::new(-20.0, 0.0),
                    Vec2::new(5.0, 3.0),
                    1.6,
                );
            });
    }

    parent
        .spawn((
            RoomProp(RoomPropKind::Steam),
            Transform::from_xyz(CURRY_POS.x, CURRY_POS.y + 48.0, 2.0),
            Visibility::Hidden,
        ))
        .with_children(|steam| {
            for index in 0..4 {
                steam
                    .spawn((
                        SteamWisp {
                            phase: index as f32 * 1.7,
                        },
                        Transform::from_xyz(index as f32 * 8.0 - 12.0, index as f32 * 8.0, 0.0),
                        Visibility::Inherited,
                    ))
                    .with_children(|wisp| {
                        circle(
                            wisp,
                            art,
                            materials,
                            Color::srgba(0.96, 0.85, 0.7, 0.18),
                            Vec2::ZERO,
                            12.0,
                            0.0,
                        );
                        circle(
                            wisp,
                            art,
                            materials,
                            Color::srgba(0.99, 0.9, 0.77, 0.14),
                            Vec2::new(4.0, 2.0),
                            7.0,
                            0.1,
                        );
                    });
            }
        });

    parent
        .spawn((
            RoomProp(RoomPropKind::Beer),
            Transform::from_xyz(TABLE_TARGET.x, TABLE_TARGET.y + 14.0, 2.0),
            Visibility::Hidden,
        ))
        .with_children(|beers| {
            for index in 0..4 {
                let x = -84.0 + index as f32 * 28.0;
                let y = index as f32 * 4.0 - 6.0;
                rect(
                    beers,
                    art,
                    materials,
                    Color::srgb(0.88, 0.64, 0.18),
                    Vec2::new(x, y),
                    Vec2::new(9.0, 20.0),
                    2.0,
                );
                rect(
                    beers,
                    art,
                    materials,
                    Color::srgba(1.0, 1.0, 0.9, 0.8),
                    Vec2::new(x, y + 10.0),
                    Vec2::new(11.0, 4.0),
                    2.1,
                );
                rect(
                    beers,
                    art,
                    materials,
                    Color::srgb(0.53, 0.34, 0.09),
                    Vec2::new(x + 8.0, y),
                    Vec2::new(4.0, 12.0),
                    2.0,
                );
            }
        });

    parent
        .spawn((
            RoomProp(RoomPropKind::CurryBowls),
            Transform::from_xyz(TABLE_TARGET.x, TABLE_TARGET.y, 2.0),
            Visibility::Hidden,
        ))
        .with_children(|bowls| {
            for index in 0..6 {
                let x = -84.0 + index as f32 * 33.0;
                let y = if index % 2 == 0 { -33.0 } else { 33.0 };
                ellipse(
                    bowls,
                    art,
                    materials,
                    Color::srgb(0.88, 0.82, 0.67),
                    Vec2::new(x, y),
                    Vec2::new(35.0, 22.0),
                    2.0,
                );
                ellipse(
                    bowls,
                    art,
                    materials,
                    Color::srgb(0.44, 0.145, 0.035),
                    Vec2::new(x, y + 2.0),
                    Vec2::new(26.0, 15.0),
                    2.1,
                );
                ellipse(
                    bowls,
                    art,
                    materials,
                    Color::srgb(0.66, 0.33, 0.08),
                    Vec2::new(x, y + 4.0),
                    Vec2::new(15.0, 8.0),
                    2.2,
                );
                rect_rot(
                    bowls,
                    art,
                    materials,
                    Color::srgba(0.97, 0.9, 0.73, 0.5),
                    Vec2::new(x + 26.0, y),
                    Vec2::new(5.0, 26.0),
                    2.0,
                    0.1,
                );
            }
        });
}

fn spawn_backyard(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    materials: &mut Assets<ColorMaterial>,
) {
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.022, 0.038, 0.085),
        Vec2::new(0.0, 235.0),
        Vec2::new(1280.0, 250.0),
        -25.0,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.045, 0.065, 0.13),
        Vec2::new(0.0, 125.0),
        Vec2::new(1280.0, 220.0),
        -24.0,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.065, 0.14, 0.07),
        Vec2::new(0.0, -155.0),
        Vec2::new(1280.0, 430.0),
        -20.0,
    );
    for row in 0..8 {
        rect(
            parent,
            art,
            materials,
            Color::srgb(0.085, 0.18, 0.085),
            Vec2::new(0.0, 40.0 - row as f32 * 52.0),
            Vec2::new(1280.0, 2.0),
            -19.0,
        );
    }
    circle(
        parent,
        art,
        materials,
        Color::srgb(0.93, 0.91, 0.76),
        Vec2::new(-490.0, 255.0),
        88.0,
        -18.0,
    );
    circle(
        parent,
        art,
        materials,
        Color::srgb(0.045, 0.065, 0.13),
        Vec2::new(-466.0, 272.0),
        78.0,
        -18.1,
    );
    for (x, y, size) in [
        (-280.0, 280.0, 3.0),
        (-150.0, 240.0, 2.0),
        (-30.0, 300.0, 2.5),
        (110.0, 258.0, 3.0),
        (260.0, 295.0, 2.0),
        (380.0, 240.0, 3.0),
        (480.0, 285.0, 2.0),
        (190.0, 215.0, 1.5),
        (-390.0, 195.0, 2.0),
    ] {
        circle(
            parent,
            art,
            materials,
            Color::srgba(0.9, 0.93, 0.85, 0.7),
            Vec2::new(x, y),
            size,
            -18.1,
        );
    }
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.18, 0.12, 0.075),
        Vec2::new(0.0, 42.0),
        Vec2::new(1280.0, 12.0),
        -10.0,
    );
    for post in 0..20 {
        let x = -560.0 + post as f32 * 59.0;
        rect(
            parent,
            art,
            materials,
            Color::srgb(0.25, 0.17, 0.1),
            Vec2::new(x, 25.0),
            Vec2::new(10.0, 44.0),
            -9.0,
        );
    }
    for light in 0..12 {
        let x = -500.0 + light as f32 * 90.0;
        circle(
            parent,
            art,
            materials,
            Color::srgba(1.0, 0.81, 0.38, 0.85),
            Vec2::new(x, 48.0),
            6.0,
            -8.0,
        );
    }
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.15, 0.10, 0.065),
        Vec2::new(455.0, -105.0),
        Vec2::new(180.0, 150.0),
        -5.0,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.23, 0.16, 0.095),
        Vec2::new(455.0, -68.0),
        Vec2::new(150.0, 54.0),
        -4.0,
    );
    rect(
        parent,
        art,
        materials,
        Color::srgb(0.07, 0.055, 0.045),
        Vec2::new(455.0, -145.0),
        Vec2::new(56.0, 100.0),
        -4.0,
    );
    circle(
        parent,
        art,
        materials,
        Color::srgb(0.055, 0.055, 0.06),
        Vec2::new(-500.0, -190.0),
        54.0,
        -4.0,
    );
    circle(
        parent,
        art,
        materials,
        Color::srgb(0.19, 0.19, 0.2),
        Vec2::new(-500.0, -190.0),
        38.0,
        -3.9,
    );
    text2d(
        parent,
        "BACKYARD DODGEBALL",
        Vec2::new(0.0, 180.0),
        22.0,
        Color::srgba(0.95, 0.88, 0.68, 0.72),
        30.0,
    );
    text2d(
        parent,
        "SPACE: throw   WASD: move   ENTER: back inside",
        Vec2::new(0.0, 145.0),
        13.0,
        Color::srgba(0.8, 0.86, 0.8, 0.65),
        30.0,
    );
}

fn spawn_characters(
    commands: &mut Commands,
    art: &Art,
    materials: &mut Assets<ColorMaterial>,
    game: &LanNight,
) {
    for (index, member) in game.roster.iter().enumerate() {
        let root = commands
            .spawn((
                Character(index),
                Facing::Down,
                Transform::from_xyz(0.0, 0.0, 6.0 + index as f32 * 0.01),
                Visibility::Hidden,
            ))
            .id();

        commands.entity(root).with_children(|parent| {
            let skin = skin_color(index);
            let shirt = shirt_color(index);
            let hair = hair_color(index);
            let accent = accent_color(index);
            let style = hair_style(index);

            ellipse(
                parent,
                art,
                materials,
                Color::srgba(0.0, 0.0, 0.0, 0.3),
                Vec2::new(0.0, -31.0),
                Vec2::new(34.0, 11.0),
                0.01,
            );
            rect(
                parent,
                art,
                materials,
                Color::srgb(0.075, 0.08, 0.11),
                Vec2::new(-7.0, -23.0),
                Vec2::new(10.0, 18.0),
                0.03,
            );
            rect(
                parent,
                art,
                materials,
                Color::srgb(0.075, 0.08, 0.11),
                Vec2::new(7.0, -23.0),
                Vec2::new(10.0, 18.0),
                0.03,
            );
            rect(
                parent,
                art,
                materials,
                shirt,
                Vec2::new(0.0, -2.0),
                Vec2::new(33.0, 34.0),
                0.05,
            );
            circle(
                parent,
                art,
                materials,
                shirt,
                Vec2::new(-17.0, 1.0),
                12.0,
                0.04,
            );
            circle(
                parent,
                art,
                materials,
                shirt,
                Vec2::new(17.0, 1.0),
                12.0,
                0.04,
            );
            rect(
                parent,
                art,
                materials,
                shirt,
                Vec2::new(-19.0, -6.0),
                Vec2::new(8.0, 21.0),
                0.06,
            );
            rect(
                parent,
                art,
                materials,
                shirt,
                Vec2::new(19.0, -6.0),
                Vec2::new(8.0, 21.0),
                0.06,
            );
            rect(
                parent,
                art,
                materials,
                Color::srgba(0.92, 0.9, 0.8, 0.45),
                Vec2::new(0.0, 8.0),
                Vec2::new(9.0, 4.0),
                0.07,
            );

            match style {
                Hair::Long => {
                    rect(
                        parent,
                        art,
                        materials,
                        hair,
                        Vec2::new(0.0, -1.0),
                        Vec2::new(45.0, 66.0),
                        0.02,
                    );
                }
                Hair::Mullet => {
                    rect(
                        parent,
                        art,
                        materials,
                        hair,
                        Vec2::new(0.0, -12.0),
                        Vec2::new(43.0, 58.0),
                        0.02,
                    );
                }
                Hair::Bob => {
                    rect(
                        parent,
                        art,
                        materials,
                        hair,
                        Vec2::new(0.0, 8.0),
                        Vec2::new(49.0, 44.0),
                        0.02,
                    );
                }
                _ => {}
            }
            circle(
                parent,
                art,
                materials,
                hair,
                Vec2::new(0.0, 25.0),
                47.0,
                0.08,
            );
            circle(
                parent,
                art,
                materials,
                skin,
                Vec2::new(0.0, 25.0),
                39.0,
                0.16,
            );
            circle(
                parent,
                art,
                materials,
                Color::srgba(0.95, 0.6, 0.52, 0.22),
                Vec2::new(-10.0, 21.0),
                7.0,
                0.18,
            );
            circle(
                parent,
                art,
                materials,
                Color::srgba(0.95, 0.6, 0.52, 0.22),
                Vec2::new(10.0, 21.0),
                7.0,
                0.18,
            );
            spawn_face(parent, art, materials, index);
            spawn_hair_front(parent, art, materials, style, hair);
            spawn_headphones(parent, art, materials, index, accent);

            for (side, phase) in [(-1.0f32, 0.0f32), (1.0, 1.7)] {
                parent
                    .spawn((
                        TapHand {
                            member: index,
                            base_x: side * 14.0,
                            phase,
                        },
                        Transform::from_xyz(side * 14.0, 55.0, 0.6),
                        Visibility::Hidden,
                    ))
                    .with_children(|hand| {
                        circle(hand, art, materials, accent, Vec2::ZERO, 16.0, 0.55);
                        circle(hand, art, materials, skin, Vec2::ZERO, 11.0, 0.6);
                        circle(
                            hand,
                            art,
                            materials,
                            Color::srgba(1.0, 1.0, 1.0, 0.17),
                            Vec2::new(-1.0, 2.0),
                            3.0,
                            0.7,
                        );
                    });
            }

            text2d(
                parent,
                member.name,
                Vec2::new(0.0, -48.0),
                11.0,
                Color::srgba(0.95, 0.92, 0.84, 0.82),
                0.2,
            );
        });
    }
}

fn spawn_face(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    materials: &mut Assets<ColorMaterial>,
    index: usize,
) {
    let ink = Color::srgb(0.08, 0.055, 0.045);
    let mouth = Color::srgb(0.30, 0.12, 0.11);
    let eye_offset = if index.is_multiple_of(3) { 1.3 } else { 0.0 };
    for facing in [Facing::Down, Facing::Up, Facing::Left, Facing::Right] {
        parent
            .spawn((
                FacePart { facing },
                Transform::default(),
                if facing == Facing::Down {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                },
            ))
            .with_children(|face| match facing {
                Facing::Down => {
                    circle(
                        face,
                        art,
                        materials,
                        ink,
                        Vec2::new(-7.0, 28.0 + eye_offset),
                        5.0,
                        0.36,
                    );
                    circle(
                        face,
                        art,
                        materials,
                        ink,
                        Vec2::new(7.0, 28.0 + eye_offset),
                        5.0,
                        0.36,
                    );
                    circle(
                        face,
                        art,
                        materials,
                        Color::srgba(1.0, 1.0, 1.0, 0.8),
                        Vec2::new(-6.0, 29.0),
                        1.8,
                        0.37,
                    );
                    circle(
                        face,
                        art,
                        materials,
                        Color::srgba(1.0, 1.0, 1.0, 0.8),
                        Vec2::new(8.0, 29.0),
                        1.8,
                        0.37,
                    );
                    rect_rot(
                        face,
                        art,
                        materials,
                        mouth,
                        Vec2::new(0.0, 18.0),
                        Vec2::new(9.0, 2.5),
                        0.36,
                        0.05,
                    );
                }
                Facing::Up => {
                    circle(face, art, materials, ink, Vec2::new(-7.0, 31.0), 4.5, 0.36);
                    circle(face, art, materials, ink, Vec2::new(7.0, 31.0), 4.5, 0.36);
                    circle(
                        face,
                        art,
                        materials,
                        Color::srgba(1.0, 1.0, 1.0, 0.75),
                        Vec2::new(-6.0, 32.0),
                        1.6,
                        0.37,
                    );
                    circle(
                        face,
                        art,
                        materials,
                        Color::srgba(1.0, 1.0, 1.0, 0.75),
                        Vec2::new(8.0, 32.0),
                        1.6,
                        0.37,
                    );
                    rect_rot(
                        face,
                        art,
                        materials,
                        mouth,
                        Vec2::new(0.0, 21.0),
                        Vec2::new(7.0, 2.0),
                        0.36,
                        -0.05,
                    );
                }
                Facing::Left => {
                    circle(face, art, materials, ink, Vec2::new(-15.0, 27.0), 4.8, 0.36);
                    circle(face, art, materials, ink, Vec2::new(-6.0, 27.0), 4.8, 0.36);
                    circle(
                        face,
                        art,
                        materials,
                        Color::srgba(1.0, 1.0, 1.0, 0.8),
                        Vec2::new(-16.0, 28.0),
                        1.7,
                        0.37,
                    );
                    circle(
                        face,
                        art,
                        materials,
                        Color::srgba(1.0, 1.0, 1.0, 0.8),
                        Vec2::new(-7.0, 28.0),
                        1.7,
                        0.37,
                    );
                    rect_rot(
                        face,
                        art,
                        materials,
                        mouth,
                        Vec2::new(-14.0, 19.0),
                        Vec2::new(8.0, 2.3),
                        0.36,
                        1.2,
                    );
                }
                Facing::Right => {
                    circle(face, art, materials, ink, Vec2::new(15.0, 27.0), 4.8, 0.36);
                    circle(face, art, materials, ink, Vec2::new(6.0, 27.0), 4.8, 0.36);
                    circle(
                        face,
                        art,
                        materials,
                        Color::srgba(1.0, 1.0, 1.0, 0.8),
                        Vec2::new(16.0, 28.0),
                        1.7,
                        0.37,
                    );
                    circle(
                        face,
                        art,
                        materials,
                        Color::srgba(1.0, 1.0, 1.0, 0.8),
                        Vec2::new(7.0, 28.0),
                        1.7,
                        0.37,
                    );
                    rect_rot(
                        face,
                        art,
                        materials,
                        mouth,
                        Vec2::new(14.0, 19.0),
                        Vec2::new(8.0, 2.3),
                        0.36,
                        -1.2,
                    );
                }
            });
    }
}

fn spawn_hair_front(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    materials: &mut Assets<ColorMaterial>,
    style: Hair,
    color: Color,
) {
    let z = 0.38;
    match style {
        Hair::SidePart => {
            rect_rot(
                parent,
                art,
                materials,
                color,
                Vec2::new(3.0, 43.0),
                Vec2::new(34.0, 9.0),
                z,
                -0.08,
            );
            rect(
                parent,
                art,
                materials,
                color,
                Vec2::new(-15.0, 39.0),
                Vec2::new(10.0, 12.0),
                z,
            );
        }
        Hair::Bob => {
            rect(
                parent,
                art,
                materials,
                color,
                Vec2::new(0.0, 42.0),
                Vec2::new(34.0, 8.0),
                z,
            );
            rect(
                parent,
                art,
                materials,
                color,
                Vec2::new(-23.0, 23.0),
                Vec2::new(9.0, 31.0),
                z,
            );
            rect(
                parent,
                art,
                materials,
                color,
                Vec2::new(23.0, 23.0),
                Vec2::new(9.0, 31.0),
                z,
            );
        }
        Hair::Mullet => {
            rect(
                parent,
                art,
                materials,
                color,
                Vec2::new(0.0, 43.0),
                Vec2::new(33.0, 8.0),
                z,
            );
            rect(
                parent,
                art,
                materials,
                color,
                Vec2::new(0.0, -12.0),
                Vec2::new(46.0, 19.0),
                0.07,
            );
        }
        Hair::Spiky => {
            for (x, rotation) in [
                (-18.0, -0.55),
                (-8.0, -0.22),
                (2.0, 0.05),
                (12.0, 0.32),
                (21.0, 0.6),
            ] {
                rect_rot(
                    parent,
                    art,
                    materials,
                    color,
                    Vec2::new(x, 45.0),
                    Vec2::new(10.0, 20.0),
                    z,
                    rotation,
                );
            }
            rect_rot(
                parent,
                art,
                materials,
                color,
                Vec2::new(0.0, 40.0),
                Vec2::new(32.0, 7.0),
                z,
                0.02,
            );
        }
        Hair::Long => {
            rect(
                parent,
                art,
                materials,
                color,
                Vec2::new(0.0, 43.0),
                Vec2::new(34.0, 8.0),
                z,
            );
            rect(
                parent,
                art,
                materials,
                color,
                Vec2::new(-23.0, 9.0),
                Vec2::new(8.0, 58.0),
                z,
            );
            rect(
                parent,
                art,
                materials,
                color,
                Vec2::new(23.0, 9.0),
                Vec2::new(8.0, 58.0),
                z,
            );
        }
        Hair::Curly => {
            for (x, y) in [
                (-20.0, 36.0),
                (-10.0, 46.0),
                (2.0, 49.0),
                (14.0, 45.0),
                (23.0, 35.0),
                (-23.0, 24.0),
                (23.0, 24.0),
            ] {
                circle(parent, art, materials, color, Vec2::new(x, y), 17.0, z);
            }
        }
        Hair::Buzz => {
            rect(
                parent,
                art,
                materials,
                color,
                Vec2::new(0.0, 43.0),
                Vec2::new(31.0, 6.0),
                z,
            );
        }
        Hair::TopKnot => {
            rect(
                parent,
                art,
                materials,
                color,
                Vec2::new(0.0, 42.0),
                Vec2::new(30.0, 7.0),
                z,
            );
            rect(
                parent,
                art,
                materials,
                color,
                Vec2::new(0.0, 49.0),
                Vec2::new(14.0, 10.0),
                z,
            );
            circle(parent, art, materials, color, Vec2::new(0.0, 57.0), 20.0, z);
        }
    }
}

fn spawn_headphones(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    materials: &mut Assets<ColorMaterial>,
    index: usize,
    accent: Color,
) {
    parent
        .spawn((
            Headphones { member: index },
            Transform::default(),
            Visibility::Hidden,
        ))
        .with_children(|phones| {
            rect(
                phones,
                art,
                materials,
                Color::srgb(0.055, 0.06, 0.07),
                Vec2::new(0.0, 51.0),
                Vec2::new(42.0, 6.0),
                0.48,
            );
            rect(
                phones,
                art,
                materials,
                accent,
                Vec2::new(-19.0, 51.0),
                Vec2::new(5.0, 26.0),
                0.49,
            );
            rect(
                phones,
                art,
                materials,
                accent,
                Vec2::new(19.0, 51.0),
                Vec2::new(5.0, 26.0),
                0.49,
            );
            circle(
                phones,
                art,
                materials,
                Color::srgb(0.04, 0.045, 0.055),
                Vec2::new(-23.0, 27.0),
                17.0,
                0.5,
            );
            circle(
                phones,
                art,
                materials,
                accent,
                Vec2::new(23.0, 27.0),
                17.0,
                0.5,
            );
            circle(
                phones,
                art,
                materials,
                Color::srgb(0.02, 0.02, 0.025),
                Vec2::new(-23.0, 27.0),
                8.0,
                0.51,
            );
            circle(
                phones,
                art,
                materials,
                Color::srgb(0.02, 0.02, 0.025),
                Vec2::new(23.0, 27.0),
                8.0,
                0.51,
            );
        });
}

fn hair_style(index: usize) -> Hair {
    [
        Hair::SidePart,
        Hair::Bob,
        Hair::Mullet,
        Hair::Spiky,
        Hair::Long,
        Hair::Curly,
        Hair::Buzz,
        Hair::TopKnot,
    ][index % 8]
}

fn hair_color(index: usize) -> Color {
    [
        Color::srgb(0.16, 0.09, 0.05),
        Color::srgb(0.38, 0.17, 0.08),
        Color::srgb(0.18, 0.12, 0.07),
        Color::srgb(0.85, 0.66, 0.30),
        Color::srgb(0.10, 0.07, 0.055),
        Color::srgb(0.48, 0.22, 0.09),
        Color::srgb(0.09, 0.09, 0.08),
        Color::srgb(0.30, 0.14, 0.07),
    ][index % 8]
}

fn skin_color(index: usize) -> Color {
    [
        Color::srgb(0.63, 0.39, 0.26),
        Color::srgb(0.87, 0.68, 0.52),
        Color::srgb(0.45, 0.27, 0.18),
        Color::srgb(0.93, 0.75, 0.59),
        Color::srgb(0.72, 0.48, 0.34),
        Color::srgb(0.52, 0.32, 0.22),
        Color::srgb(0.82, 0.61, 0.45),
        Color::srgb(0.35, 0.22, 0.15),
    ][index % 8]
}

fn shirt_color(index: usize) -> Color {
    [
        Color::srgb(0.10, 0.35, 0.42),
        Color::srgb(0.52, 0.18, 0.24),
        Color::srgb(0.22, 0.35, 0.16),
        Color::srgb(0.48, 0.29, 0.10),
        Color::srgb(0.30, 0.19, 0.39),
        Color::srgb(0.14, 0.25, 0.36),
        Color::srgb(0.42, 0.34, 0.14),
        Color::srgb(0.32, 0.18, 0.30),
    ][index % 8]
}

fn accent_color(index: usize) -> Color {
    [
        Color::srgb(0.25, 0.78, 0.72),
        Color::srgb(0.95, 0.50, 0.55),
        Color::srgb(0.63, 0.88, 0.32),
        Color::srgb(1.0, 0.76, 0.27),
        Color::srgb(0.75, 0.50, 0.98),
        Color::srgb(0.35, 0.68, 0.98),
        Color::srgb(0.94, 0.87, 0.42),
        Color::srgb(0.92, 0.51, 0.82),
    ][index % 8]
}

pub fn player_movement(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    game: Res<LanNight>,
    mut characters: Query<(&Character, &mut Transform, &mut Facing)>,
) {
    if !game.scene.allows_movement() || (game.scene == Scene::Prep && game.role == Role::Guest) {
        return;
    }

    let mut direction = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        direction.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        direction.x += 1.0;
    }
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        direction.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        direction.y -= 1.0;
    }
    if direction == Vec2::ZERO {
        return;
    }
    direction = direction.normalize();

    for (character, mut transform, mut facing) in &mut characters {
        if character.0 != game.player_index {
            continue;
        }
        transform.translation += (direction * 235.0 * time.delta_secs()).extend(0.0);
        if game.scene == Scene::Dodgeball {
            transform.translation.x = transform.translation.x.clamp(-520.0, 520.0);
            transform.translation.y = transform.translation.y.clamp(-125.0, 190.0);
        } else {
            transform.translation.x = transform.translation.x.clamp(ROOM_MIN_X, ROOM_MAX_X);
            transform.translation.y = transform.translation.y.clamp(ROOM_MIN_Y, ROOM_MAX_Y);
        }
        *facing = if direction.x.abs() > direction.y.abs() {
            if direction.x > 0.0 {
                Facing::Right
            } else {
                Facing::Left
            }
        } else if direction.y > 0.0 {
            Facing::Up
        } else {
            Facing::Down
        };
    }
}

pub fn layout_for_scene(
    game: Res<LanNight>,
    mut last_epoch: Local<u64>,
    mut characters: Query<(&Character, &mut Transform, &mut Facing)>,
) {
    if *last_epoch == game.scene_epoch {
        return;
    }
    *last_epoch = game.scene_epoch;

    let present: Vec<usize> = game
        .roster
        .iter()
        .enumerate()
        .filter(|(_, member)| member.present)
        .map(|(index, _)| index)
        .collect();
    let gather_count = present.len().max(1);

    for (character, mut transform, mut facing) in &mut characters {
        let index = character.0;
        let mut direction = Facing::Down;
        let position = match game.scene {
            Scene::Title => {
                let shown = game.crew_size.clamp(MIN_CREW, MAX_CREW) as usize;
                let start = -((shown as f32 - 1.0) * 102.0) / 2.0;
                Vec2::new(start + index as f32 * 102.0, -228.0)
            }
            Scene::Prep => {
                if index == 0 {
                    if game.role == Role::Host {
                        MEETING_POS
                    } else {
                        game.prep_target().unwrap_or(MEETING_POS)
                    }
                } else {
                    Vec2::ZERO
                }
            }
            Scene::Arrivals => {
                if index == 0 {
                    MEETING_POS
                } else {
                    seat_pos(index)
                }
            }
            Scene::Round => {
                direction = Facing::Up;
                seat_pos(index)
            }
            Scene::Dodgeball => {
                let player_in_present = present.contains(&game.player_index);
                let order = if index == game.player_index {
                    0
                } else {
                    present
                        .iter()
                        .position(|candidate| *candidate == index)
                        .unwrap_or(0)
                        + usize::from(player_in_present)
                };
                let pos = yard_pos(order.min(MAX_CREW as usize - 1));
                direction = Facing::Right;
                pos
            }
            Scene::Meal | Scene::Break => {
                let order = present
                    .iter()
                    .position(|candidate| *candidate == index)
                    .unwrap_or(0);
                gathering_pos(order, gather_count)
            }
            Scene::LateArrival => {
                if index == 0 {
                    MEETING_POS
                } else {
                    seat_pos(index)
                }
            }
            Scene::Packup => {
                direction = Facing::Down;
                seat_pos(index) + Vec2::new(0.0, 48.0)
            }
            Scene::Results => seat_pos(index),
        };
        transform.translation.x = position.x;
        transform.translation.y = position.y;
        *facing = direction;
    }
}

pub fn sync_layers(game: Res<LanNight>, mut layers: Query<(&LayerRoot, &mut Visibility)>) {
    for (layer, mut visibility) in &mut layers {
        *visibility = if layer.outdoor == (game.scene == Scene::Dodgeball) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn sync_characters(
    time: Res<Time>,
    game: Res<LanNight>,
    mut characters: Query<(&Character, &mut Transform, &mut Visibility, &mut Facing)>,
) {
    for (character, mut transform, mut visibility, mut facing) in &mut characters {
        let index = character.0;
        let visible = match game.scene {
            Scene::Title => index < game.crew_size as usize,
            Scene::Prep => index == 0,
            Scene::Results => false,
            _ => game.roster.get(index).is_some_and(|member| member.present),
        };
        *visibility = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };

        if game.scene == Scene::Prep
            && game.role == Role::Guest
            && index == 0
            && let Some(target) = game.prep_target()
        {
            transform.translation.x = target.x;
            transform.translation.y = target.y + 26.0;
        }

        if game.scene == Scene::Arrivals
            && let Some(guest) = game.arrival.guest
            && guest == index
        {
            let destination = seat_pos(index);
            match game.arrival.stage {
                ArrivalStage::Entering | ArrivalStage::Greeting => {
                    transform.translation.x = DOOR_POS.x;
                    transform.translation.y = DOOR_POS.y;
                    *facing = Facing::Down;
                }
                ArrivalStage::Walking => {
                    let pos =
                        DOOR_POS.lerp(destination, game.arrival.walk_progress.clamp(0.0, 1.0));
                    transform.translation.x = pos.x;
                    transform.translation.y = pos.y;
                    *facing = Facing::Up;
                }
                ArrivalStage::Settling => {
                    transform.translation.x = destination.x;
                    transform.translation.y = destination.y;
                    *facing = Facing::Up;
                }
                _ => {}
            }
        }

        if game.scene == Scene::LateArrival
            && let Some(late) = game.late_index()
            && late == index
            && game.roster[late].present
        {
            let t = ((game.scene_elapsed - 1.2) / 3.2).clamp(0.0, 1.0);
            let pos = DOOR_POS.lerp(seat_pos(index), t);
            transform.translation.x = pos.x;
            transform.translation.y = pos.y;
            *facing = Facing::Up;
        }

        if game.scene == Scene::Dodgeball && index != game.player_index {
            transform.rotation =
                Quat::from_rotation_z((time.elapsed_secs() * 2.1 + index as f32).sin() * 0.06);
        } else {
            transform.rotation = Quat::IDENTITY;
        }
    }
}

pub fn sync_faces(
    mut faces: Query<(&FacePart, &ChildOf, &mut Visibility)>,
    facings: Query<&Facing, With<Character>>,
) {
    for (face, child_of, mut visibility) in &mut faces {
        let facing = facings
            .get(child_of.parent())
            .copied()
            .unwrap_or(Facing::Down);
        *visibility = if face.facing == facing {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn animate_hands(
    time: Res<Time>,
    game: Res<LanNight>,
    mut hands: Query<(&TapHand, &mut Transform, &mut Visibility)>,
) {
    for (hand, mut transform, mut visibility) in &mut hands {
        let is_gaming = game.scene == Scene::Round
            && game
                .roster
                .get(hand.member)
                .is_some_and(|member| member.present);
        *visibility = if is_gaming {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if is_gaming {
            let t = time.elapsed_secs();
            transform.translation.x = hand.base_x + (t * 17.0 + hand.phase).sin() * 3.0;
            transform.translation.y = 55.0 + (t * 23.0 + hand.phase).cos() * 2.0;
        }
    }
}

pub fn sync_headphones(game: Res<LanNight>, mut headphones: Query<(&Headphones, &mut Visibility)>) {
    for (phones, mut visibility) in &mut headphones {
        let show = game.scene == Scene::Round
            && game
                .roster
                .get(phones.member)
                .is_some_and(|member| member.present);
        *visibility = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn sync_equipment(game: Res<LanNight>, mut equipment: Query<(&Equipment, &mut Visibility)>) {
    for (rig, mut visibility) in &mut equipment {
        let show = matches!(
            game.scene,
            Scene::Prep
                | Scene::Arrivals
                | Scene::Round
                | Scene::Meal
                | Scene::LateArrival
                | Scene::Break
                | Scene::Packup
        ) && game.roster.get(rig.0).is_some_and(|member| {
            member.present
                && member.set_up
                && !(game.scene == Scene::Packup && game.scene_elapsed > 5.0)
        });
        *visibility = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn sync_table(
    game: Res<LanNight>,
    characters: Query<(&Character, &Transform), Without<TableProp>>,
    mut tables: Query<&mut Transform, With<TableProp>>,
) {
    for mut table in &mut tables {
        if game.scene == Scene::Prep && game.prep_step == 2 {
            if let Some((_, player)) = characters
                .iter()
                .find(|(character, _)| character.0 == game.player_index)
            {
                table.translation.x = player.translation.x;
                table.translation.y = player.translation.y + 38.0;
            }
        } else {
            let target = match game.scene {
                Scene::Prep => game.table_position(),
                _ => TABLE_TARGET,
            };
            table.translation.x = target.x;
            table.translation.y = target.y;
        }
        table.translation.z = 1.0;
    }
}

pub fn sync_prep_marker(
    time: Res<Time>,
    game: Res<LanNight>,
    mut marker: Query<(&mut Transform, &mut Visibility), With<PrepMarker>>,
) {
    for (mut transform, mut visibility) in &mut marker {
        let show = game.scene == Scene::Prep && !game.prep_complete;
        *visibility = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if let Some(target) = game.prep_target() {
            transform.translation.x = target.x;
            transform.translation.y = target.y;
            let pulse = 1.0 + (time.elapsed_secs() * 3.4).sin() * 0.08;
            transform.scale = Vec3::new(pulse, pulse, 1.0);
        }
    }
}

pub fn sync_room_props(game: Res<LanNight>, mut props: Query<(&RoomProp, &mut Visibility)>) {
    for (prop, mut visibility) in &mut props {
        let show = match prop.0 {
            RoomPropKind::BoardPickup(board) => {
                game.scene == Scene::Prep
                    && ((board == 0 && game.prep_step == 3) || (board == 1 && game.prep_step == 5))
            }
            RoomPropKind::BoardSocket(board) => {
                if game.scene == Scene::Prep {
                    (board == 0 && game.prep_step > 4) || (board == 1 && game.prep_step > 6)
                } else {
                    game.scene.is_house() && game.prep_complete
                }
            }
            RoomPropKind::Beer => matches!(game.scene, Scene::Break | Scene::Meal),
            RoomPropKind::CurryBowls => game.scene == Scene::Meal,
            RoomPropKind::Steam => {
                game.curry_started && game.scene.is_house() && game.scene != Scene::Title
            }
        };
        *visibility = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn animate_steam(time: Res<Time>, mut steam: Query<(&SteamWisp, &mut Transform)>) {
    for (wisp, mut transform) in &mut steam {
        let rise = (time.elapsed_secs() * 10.0 + wisp.phase * 6.0) % 48.0;
        transform.translation.y = rise;
        transform.translation.x = (time.elapsed_secs() * 1.4 + wisp.phase).sin() * 5.0;
    }
}

pub fn sync_selection_ring(
    time: Res<Time>,
    game: Res<LanNight>,
    characters: Query<(&Character, &Transform), Without<SelectionRing>>,
    mut ring: Query<(&mut Transform, &mut Visibility), With<SelectionRing>>,
) {
    for (mut transform, mut visibility) in &mut ring {
        *visibility = if game.scene == Scene::Title {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if let Some((_, player)) = characters
            .iter()
            .find(|(character, _)| character.0 == game.player_index)
        {
            transform.translation.x = player.translation.x;
            transform.translation.y = player.translation.y - 24.0;
            transform.scale = Vec3::splat(1.0 + (time.elapsed_secs() * 2.3).sin() * 0.06);
        }
    }
}

pub fn dodgeball_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<LanNight>,
    art: Res<Art>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut commands: Commands,
    characters: Query<(&Character, &Transform)>,
) {
    if game.scene != Scene::Dodgeball || !keys.just_pressed(KeyCode::Space) {
        return;
    }
    let Some((_, player_transform)) = characters
        .iter()
        .find(|(character, _)| character.0 == game.player_index)
    else {
        return;
    };
    let targets: Vec<&Transform> = characters
        .iter()
        .filter(|(character, _)| {
            character.0 != game.player_index
                && game
                    .roster
                    .get(character.0)
                    .is_some_and(|member| member.present)
        })
        .map(|(_, transform)| transform)
        .collect();
    if targets.is_empty() {
        return;
    }
    let target = targets[(time.elapsed_secs() * 3.0) as usize % targets.len()];
    let origin = player_transform.translation.truncate() + Vec2::new(20.0, 22.0);
    let direction = (target.translation.truncate() - origin).normalize_or_zero();
    commands.spawn((
        Mesh2d(art.circle.clone()),
        MeshMaterial2d(materials.add(Color::srgb(0.95, 0.27, 0.10))),
        Transform {
            translation: origin.extend(20.0),
            scale: Vec2::splat(16.0).extend(1.0),
            ..default()
        },
        Ball {
            velocity: direction * 720.0,
            life: 1.2,
        },
    ));
    game.dodgeball_throws += 1;
    game.dodgeball_throw_flash = 0.25;
}

pub fn move_balls(
    time: Res<Time>,
    mut commands: Commands,
    mut balls: Query<(Entity, &mut Ball, &mut Transform)>,
) {
    for (entity, mut ball, mut transform) in &mut balls {
        ball.life -= time.delta_secs();
        transform.translation += (ball.velocity * time.delta_secs()).extend(0.0);
        transform.rotation *= Quat::from_rotation_z(9.0 * time.delta_secs());
        if ball.life <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}
