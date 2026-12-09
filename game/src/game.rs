#[cfg(not(target_arch = "wasm32"))]
use std::time::{SystemTime, UNIX_EPOCH};
#[cfg(target_arch = "wasm32")]
use web_time::{SystemTime, UNIX_EPOCH};

use bevy::app::AppExit;
use bevy::prelude::*;

use crate::net::LanDb;
use crate::world::Character;

pub const MIN_CREW: u32 = 4;
pub const MAX_CREW: u32 = 8;
pub const TOTAL_ROUNDS: u32 = 5;
pub const ROUND_SECONDS: f32 = 22.0;
pub const ROUND_RESULT_SECONDS: f32 = 7.0;

pub const ROOM_MIN_X: f32 = -510.0;
pub const ROOM_MAX_X: f32 = 510.0;
pub const ROOM_MIN_Y: f32 = -260.0;
pub const ROOM_MAX_Y: f32 = 270.0;
pub const DOOR_POS: Vec2 = Vec2::new(0.0, -255.0);
pub const MEETING_POS: Vec2 = Vec2::new(0.0, -155.0);
pub const TABLE_START: Vec2 = Vec2::new(-235.0, -205.0);
pub const TABLE_TARGET: Vec2 = Vec2::new(230.0, -25.0);
pub const CURRY_POS: Vec2 = Vec2::new(-458.0, 42.0);
pub const BOARD_SHELF: Vec2 = Vec2::new(-455.0, -190.0);
pub const BOARD_SOCKET_1: Vec2 = Vec2::new(-490.0, -105.0);
pub const BOARD_SOCKET_2: Vec2 = Vec2::new(-490.0, -155.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Scene {
    #[default]
    Title,
    Prep,
    Arrivals,
    Round,
    Dodgeball,
    Meal,
    LateArrival,
    Break,
    Packup,
    Results,
}

impl Scene {
    pub fn label(self) -> &'static str {
        match self {
            Self::Title => "THE INVITE",
            Self::Prep => "LOUNGE ROOM SETUP",
            Self::Arrivals => "DOORBELLS",
            Self::Round => "GAMING",
            Self::Dodgeball => "DODGEBALL BREAK",
            Self::Meal => "CURRY BREAK",
            Self::LateArrival => "THE LATE ONE",
            Self::Break => "BEER BREAK",
            Self::Packup => "PACKING UP",
            Self::Results => "NIGHT OVER",
        }
    }

    pub fn is_house(self) -> bool {
        self != Self::Dodgeball && self != Self::Results
    }

    pub fn allows_movement(self) -> bool {
        matches!(self, Self::Prep | Self::Arrivals | Self::Dodgeball)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Host,
    Guest,
}

impl Role {
    pub fn label(self) -> &'static str {
        match self {
            Self::Host => "HOST",
            Self::Guest => "GUEST",
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hair {
    SidePart,
    Bob,
    Mullet,
    Spiky,
    Long,
    Curly,
    Buzz,
    TopKnot,
}

impl Hair {
    pub fn label(self) -> &'static str {
        match self {
            Self::SidePart => "side part",
            Self::Bob => "bob",
            Self::Mullet => "mullet",
            Self::Spiky => "spiky",
            Self::Long => "long",
            Self::Curly => "curly",
            Self::Buzz => "buzz",
            Self::TopKnot => "top knot",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrivalKind {
    Host,
    OnTime,
    Late,
    NoShow,
    Bench,
}

#[derive(Clone, Debug)]
pub struct Member {
    pub name: &'static str,
    pub hair: Hair,
    pub arrival: ArrivalKind,
    pub present: bool,
    pub set_up: bool,
    pub score: u32,
    pub skill: f32,
}

impl Member {
    pub fn is_attending(&self) -> bool {
        matches!(
            self.arrival,
            ArrivalKind::Host | ArrivalKind::OnTime | ArrivalKind::Late
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ArrivalStage {
    #[default]
    Waiting,
    Entering,
    Greeting,
    Walking,
    Settling,
    Done,
}

#[derive(Clone, Debug, Default)]
pub struct ArrivalState {
    pub queue: Vec<usize>,
    pub next: usize,
    pub stage: ArrivalStage,
    pub timer: f32,
    pub guest: Option<usize>,
    pub walk_progress: f32,
    pub greeted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComboKey {
    W,
    A,
    S,
    D,
    Q,
    E,
    R,
    F,
    G,
    H,
    One,
    Two,
    Three,
    Four,
    Shift,
}

impl ComboKey {
    pub fn label(self) -> &'static str {
        match self {
            Self::W => "W",
            Self::A => "A",
            Self::S => "S",
            Self::D => "D",
            Self::Q => "Q",
            Self::E => "E",
            Self::R => "R",
            Self::F => "F",
            Self::G => "G",
            Self::H => "H",
            Self::One => "1",
            Self::Two => "2",
            Self::Three => "3",
            Self::Four => "4",
            Self::Shift => "SHIFT",
        }
    }

    pub fn from_keycode(code: KeyCode) -> Option<Self> {
        Some(match code {
            KeyCode::KeyW => Self::W,
            KeyCode::KeyA => Self::A,
            KeyCode::KeyS => Self::S,
            KeyCode::KeyD => Self::D,
            KeyCode::KeyQ => Self::Q,
            KeyCode::KeyE => Self::E,
            KeyCode::KeyR => Self::R,
            KeyCode::KeyF => Self::F,
            KeyCode::KeyG => Self::G,
            KeyCode::KeyH => Self::H,
            KeyCode::Digit1 => Self::One,
            KeyCode::Digit2 => Self::Two,
            KeyCode::Digit3 => Self::Three,
            KeyCode::Digit4 => Self::Four,
            KeyCode::ShiftLeft | KeyCode::ShiftRight => Self::Shift,
            _ => return None,
        })
    }
}

pub fn desk_x(index: usize) -> f32 {
    -420.0 + index as f32 * 120.0
}

pub fn seat_pos(index: usize) -> Vec2 {
    Vec2::new(desk_x(index), 184.0)
}

pub fn gathering_pos(index: usize, count: usize) -> Vec2 {
    let angle = std::f32::consts::TAU * index as f32 / count.max(1) as f32;
    Vec2::new(
        TABLE_TARGET.x + angle.cos() * 245.0,
        TABLE_TARGET.y + angle.sin() * 150.0 - 15.0,
    )
}

pub fn yard_pos(index: usize) -> Vec2 {
    match index {
        0 => Vec2::new(-340.0, -20.0),
        1 => Vec2::new(230.0, 90.0),
        2 => Vec2::new(350.0, 15.0),
        3 => Vec2::new(260.0, -80.0),
        4 => Vec2::new(420.0, 110.0),
        5 => Vec2::new(410.0, -70.0),
        6 => Vec2::new(180.0, -130.0),
        _ => Vec2::new(310.0, 150.0),
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PrepTask {
    pub title: &'static str,
    pub target: Vec2,
}

const PREP_TASKS: [PrepTask; 8] = [
    PrepTask {
        title: "Start the 10-hour massaman beef curry",
        target: CURRY_POS,
    },
    PrepTask {
        title: "Grab the table from the entryway",
        target: TABLE_START,
    },
    PrepTask {
        title: "Push the table into the loungeroom",
        target: TABLE_TARGET,
    },
    PrepTask {
        title: "Grab powerboard #1",
        target: BOARD_SHELF,
    },
    PrepTask {
        title: "Plug powerboard #1 into the wall",
        target: BOARD_SOCKET_1,
    },
    PrepTask {
        title: "Grab powerboard #2",
        target: BOARD_SHELF,
    },
    PrepTask {
        title: "Plug powerboard #2 into the wall",
        target: BOARD_SOCKET_2,
    },
    PrepTask {
        title: "Set up your PC, monitor and peripherals",
        target: Vec2::new(-420.0, 105.0),
    },
];

#[derive(Resource)]
pub struct LanNight {
    pub scene: Scene,
    pub role: Role,
    pub crew_size: u32,
    pub roster: Vec<Member>,
    pub player_index: usize,
    pub scene_epoch: u64,
    pub scene_elapsed: f32,
    pub seed: u64,
    pub rng: u64,
    pub session_id: String,

    pub prep_step: usize,
    pub prep_done_timer: f32,
    pub auto_prep_timer: f32,
    pub carrying_table: bool,
    pub curry_started: bool,
    pub prep_complete: bool,

    pub arrival: ArrivalState,
    pub missing_name: String,
    pub late_name: String,

    pub round_no: u32,
    pub round_timer: f32,
    pub round_result_timer: f32,
    pub round_playing: bool,
    pub round_scores: Vec<u32>,
    pub round_tick: f32,
    pub combo: Vec<ComboKey>,
    pub combo_progress: usize,
    pub combo_flash: f32,
    pub round_winner: Option<usize>,
    pub nek_plek_shown: bool,

    pub beers: u32,
    pub dodgeball_timer: f32,
    pub dodgeball_throws: u32,
    pub dodgeball_throw_flash: f32,
    pub break_next_round: u32,

    pub dialogue: String,
    pub callout: String,
    pub callout_timer: f32,
}

impl Default for LanNight {
    fn default() -> Self {
        let crew_size = 6;
        let role = Role::Host;
        let roster = make_roster(crew_size);
        Self {
            scene: Scene::Title,
            role,
            crew_size,
            roster,
            player_index: 0,
            scene_epoch: 1,
            scene_elapsed: 0.0,
            seed: 1,
            rng: 1,
            session_id: String::new(),
            prep_step: 0,
            prep_done_timer: 0.0,
            auto_prep_timer: 0.0,
            carrying_table: false,
            curry_started: false,
            prep_complete: false,
            arrival: ArrivalState::default(),
            missing_name: String::new(),
            late_name: String::new(),
            round_no: 0,
            round_timer: 0.0,
            round_result_timer: 0.0,
            round_playing: false,
            round_scores: vec![0; MAX_CREW as usize],
            round_tick: 0.0,
            combo: Vec::new(),
            combo_progress: 0,
            combo_flash: 0.0,
            round_winner: None,
            nek_plek_shown: false,
            beers: 0,
            dodgeball_timer: 0.0,
            dodgeball_throws: 0,
            dodgeball_throw_flash: 0.0,
            break_next_round: 0,
            dialogue: "A LAN night is a sacred and logistically demanding thing.".into(),
            callout: String::new(),
            callout_timer: 0.0,
        }
    }
}

impl LanNight {
    pub fn player(&self) -> &Member {
        &self.roster[self.player_index]
    }

    pub fn host_name(&self) -> &str {
        self.roster[0].name
    }

    pub fn player_name(&self) -> &str {
        self.player().name
    }

    pub fn late_index(&self) -> Option<usize> {
        self.roster
            .iter()
            .position(|member| member.arrival == ArrivalKind::Late)
    }

    pub fn missing_index(&self) -> Option<usize> {
        self.roster
            .iter()
            .position(|member| member.arrival == ArrivalKind::NoShow)
    }

    pub fn active_guest_name(&self) -> Option<&str> {
        self.arrival
            .guest
            .and_then(|index| self.roster.get(index))
            .map(|member| member.name)
    }

    pub fn on_time_count(&self) -> usize {
        self.roster
            .iter()
            .filter(|member| member.arrival == ArrivalKind::OnTime)
            .count()
    }

    pub fn next_task(&self) -> Option<PrepTask> {
        PREP_TASKS.get(self.prep_step).copied()
    }

    pub fn prep_task_label(&self) -> String {
        if self.prep_complete {
            return "Prep complete. Ten hours pass in a montage.".into();
        }
        self.next_task()
            .map(|task| format!("{}/8  {}", self.prep_step + 1, task.title))
            .unwrap_or_default()
    }

    pub fn prep_target(&self) -> Option<Vec2> {
        self.next_task().map(|task| task.target)
    }

    pub fn table_position(&self) -> Vec2 {
        match self.prep_step {
            0 | 1 => TABLE_START,
            2 => TABLE_START,
            _ => TABLE_TARGET,
        }
    }

    pub fn reconfigure(&mut self) {
        self.roster = make_roster(self.crew_size);
        self.ensure_player_selection();
        self.populate_special_names();
        self.scene_epoch += 1;
    }

    fn ensure_player_selection(&mut self) {
        if self.player_index == 0 {
            self.role = Role::Host;
            return;
        }

        let still_selectable = self
            .roster
            .get(self.player_index)
            .is_some_and(|member| member.arrival == ArrivalKind::OnTime);
        if !still_selectable {
            self.player_index = 0;
            self.role = Role::Host;
        } else {
            self.role = Role::Guest;
        }
    }

    /// Cycle the selected character through the host and the on-time guests.
    /// The late guest and the no-show are deliberately not playable.
    pub fn cycle_player(&mut self, direction: isize) {
        self.ensure_player_selection();

        let selectable: Vec<usize> = self
            .roster
            .iter()
            .enumerate()
            .filter(|(_, member)| matches!(member.arrival, ArrivalKind::Host | ArrivalKind::OnTime))
            .map(|(index, _)| index)
            .collect();
        if selectable.is_empty() {
            return;
        }

        let current = selectable
            .iter()
            .position(|index| *index == self.player_index)
            .unwrap_or(0);
        let next = (current as isize + direction).rem_euclid(selectable.len() as isize) as usize;
        self.player_index = selectable[next];
        self.role = if self.player_index == 0 {
            Role::Host
        } else {
            Role::Guest
        };
    }

    fn populate_special_names(&mut self) {
        self.late_name = self
            .late_index()
            .map(|index| self.roster[index].name.to_owned())
            .unwrap_or_default();
        self.missing_name = self
            .missing_index()
            .map(|index| self.roster[index].name.to_owned())
            .unwrap_or_default();
    }

    pub fn start_night(&mut self, db: &mut LanDb) {
        self.reconfigure();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        self.seed = now.as_nanos() as u64 ^ 0x51A4_2D1E_05A1_9E11;
        self.rng = self.seed | 1;
        self.session_id = format!("lan-{}", now.as_secs());
        self.prep_step = 0;
        self.prep_done_timer = 0.0;
        self.auto_prep_timer = 0.0;
        self.carrying_table = false;
        self.curry_started = false;
        self.prep_complete = false;
        self.arrival = ArrivalState::default();
        self.round_no = 0;
        self.round_timer = 0.0;
        self.round_result_timer = 0.0;
        self.round_playing = false;
        self.round_scores = vec![0; self.roster.len()];
        self.round_winner = None;
        self.nek_plek_shown = false;
        self.beers = 0;
        self.dodgeball_timer = 0.0;
        self.dodgeball_throws = 0;
        self.callout.clear();
        self.callout_timer = 0.0;
        for member in &mut self.roster {
            member.present = false;
            member.set_up = false;
            member.score = 0;
        }
        self.roster[0].present = true;
        if self.role == Role::Guest {
            self.roster[self.player_index].set_up = true;
        }

        self.scene = Scene::Prep;
        self.scene_elapsed = 0.0;
        self.scene_epoch += 1;
        self.dialogue = if self.role == Role::Host {
            "Host POV: curry on first, then the heavy lifting. The lounge room must be ready before anyone knocks.".into()
        } else {
            "Host POV: your host starts the curry early and turns the loungeroom into a LAN cave."
                .into()
        };

        db.queue_create(
            &self.session_id,
            "Slander LAN Night",
            self.host_name(),
            self.seed,
            self.crew_size,
        );
        for member in &self.roster {
            if member.arrival == ArrivalKind::Bench || member.arrival == ArrivalKind::Host {
                continue;
            }
            let role = match member.arrival {
                ArrivalKind::Late => "late",
                ArrivalKind::NoShow => "no-show",
                _ => "guest",
            };
            db.queue_attendee(&self.session_id, member.name, member.hair.label(), role);
        }
        db.queue_log(
            &self.session_id,
            "prep",
            "The host starts the 10-hour massaman curry and preps the loungeroom.",
        );
    }

    pub fn return_to_title(&mut self) {
        self.scene = Scene::Title;
        self.scene_elapsed = 0.0;
        self.scene_epoch += 1;
        self.reconfigure();
        for member in &mut self.roster {
            member.present = false;
            member.set_up = false;
            member.score = 0;
        }
        self.round_no = 0;
        self.round_playing = false;
        self.callout.clear();
        self.callout_timer = 0.0;
        self.dialogue = "A LAN night is a sacred and logistically demanding thing.".into();
    }

    pub fn menu_guest_breakdown(&self) -> String {
        let late = usize::from(self.late_index().is_some());
        let absent = usize::from(self.missing_index().is_some());
        let on_time = self.on_time_count();
        format!(
            "{} arriving on time + {} late + {} no-show\n{} people on the roster; {} will actually game.",
            on_time,
            late,
            absent,
            self.crew_size,
            self.crew_size.saturating_sub(1)
        )
    }

    pub fn begin_arrivals(&mut self, db: &mut LanDb) {
        self.scene = Scene::Arrivals;
        self.scene_elapsed = 0.0;
        self.scene_epoch += 1;
        self.roster[0].present = true;
        self.roster[0].set_up = self.role == Role::Guest || self.prep_complete;
        self.roster[self.player_index].present = true;
        self.roster[self.player_index].set_up = true;

        let queue: Vec<usize> = self
            .roster
            .iter()
            .enumerate()
            .filter(|(index, member)| {
                member.arrival == ArrivalKind::OnTime && *index != self.player_index
            })
            .map(|(index, _)| index)
            .collect();

        self.arrival = ArrivalState {
            queue,
            next: 0,
            stage: ArrivalStage::Waiting,
            timer: 0.8,
            guest: None,
            walk_progress: 0.0,
            greeted: false,
        };
        self.dialogue = if self.role == Role::Host {
            "Knock knock. Greet each guest at the door: walk close and press E, or let them in after a moment.".into()
        } else {
            format!(
                "{} opens the door. You arrived with the early crew and your rig is already warming up.",
                self.host_name()
            )
        };
        self.callout = "THE CREW ARRIVES".into();
        self.callout_timer = 2.0;

        db.queue_phase(&self.session_id, "arrivals");
        db.queue_log(
            &self.session_id,
            "arrivals",
            "The early crew starts arriving, one at a time.",
        );
    }

    fn begin_round_impl(&mut self, round_no: u32, db: &mut LanDb) {
        self.scene = Scene::Round;
        self.scene_elapsed = 0.0;
        self.scene_epoch += 1;
        self.round_no = round_no;
        self.round_timer = ROUND_SECONDS;
        self.round_result_timer = 0.0;
        self.round_playing = true;
        self.round_scores = vec![0; self.roster.len()];
        self.round_tick = 0.0;
        self.round_winner = None;
        self.nek_plek_shown = false;
        self.new_combo();
        self.callout = format!("ROUND {} OF {}", round_no, TOTAL_ROUNDS);
        self.callout_timer = 2.0;
        self.dialogue = match round_no {
            1 => "Four rigs hum. Headphones click in. The first round is live - hit the combos."
                .into(),
            2 => "Round two. The room smells like warm electronics, beer and curry.".into(),
            3 => format!(
                "{} finally made it. Chair found, headset on. Round three starts late.",
                self.late_name
            ),
            4 => "Round four. Somebody is about to scream NEK PLEK. It is inevitable.".into(),
            _ => "Last round. Winner takes the night, or at least the bragging rights.".into(),
        };
        db.queue_phase(&self.session_id, &format!("round-{round_no}"));
        db.queue_log(
            &self.session_id,
            "gaming",
            &format!("Round {round_no} of {TOTAL_ROUNDS} begins."),
        );
    }

    pub fn begin_round(&mut self, round_no: u32, db: &mut LanDb) {
        self.begin_round_impl(round_no, db);
    }

    fn new_combo(&mut self) {
        const KEYS: [ComboKey; 15] = [
            ComboKey::W,
            ComboKey::A,
            ComboKey::S,
            ComboKey::D,
            ComboKey::Q,
            ComboKey::E,
            ComboKey::R,
            ComboKey::F,
            ComboKey::G,
            ComboKey::H,
            ComboKey::One,
            ComboKey::Two,
            ComboKey::Three,
            ComboKey::Four,
            ComboKey::Shift,
        ];
        let length = 3 + (self.random() % 3) as usize;
        self.combo = (0..length)
            .map(|_| KEYS[(self.random() as usize) % KEYS.len()])
            .collect();
        self.combo_progress = 0;
    }

    fn random(&mut self) -> u64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng
    }

    pub fn combo_target_text(&self) -> String {
        self.combo
            .iter()
            .enumerate()
            .map(|(index, key)| {
                if index < self.combo_progress {
                    format!("[{}]", key.label())
                } else {
                    format!(" {} ", key.label())
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn press_combo_key(&mut self, key: ComboKey) {
        if !self.round_playing {
            return;
        }
        let expected = self.combo.get(self.combo_progress).copied();
        if expected == Some(key) {
            self.combo_progress += 1;
            self.combo_flash = 0.18;
            if self.combo_progress >= self.combo.len() {
                let award = 120 + self.combo.len() as u32 * 28;
                self.round_scores[self.player_index] += award;
                self.new_combo();
            }
        } else {
            self.combo_progress = 0;
            self.round_scores[self.player_index] =
                self.round_scores[self.player_index].saturating_sub(8);
            self.combo_flash = 0.35;
        }
    }

    fn finish_round(&mut self, db: &mut LanDb) {
        self.round_playing = false;
        self.round_result_timer = ROUND_RESULT_SECONDS;

        let present: Vec<usize> = self
            .roster
            .iter()
            .enumerate()
            .filter(|(_, member)| member.present)
            .map(|(index, _)| index)
            .collect();
        let winner = present
            .iter()
            .copied()
            .max_by_key(|index| self.round_scores[*index]);

        self.round_winner = winner;
        for &index in &present {
            self.roster[index].score += self.round_scores[index];
        }

        if let Some(winner) = winner {
            self.callout = format!(
                "{} WINS ROUND {}",
                self.roster[winner].name.to_uppercase(),
                self.round_no
            );
            self.callout_timer = ROUND_RESULT_SECONDS;
            self.dialogue = format!(
                "{} takes it with {}. {} refuses to check the scoreboard.",
                self.roster[winner].name,
                self.round_scores[winner],
                self.roster[self.player_index].name
            );
            let winner_name = self.roster[winner].name.to_owned();
            db.queue_log(
                &self.session_id,
                "gaming",
                &format!(
                    "Round {}: {} wins with {} points.",
                    self.round_no, winner_name, self.round_scores[winner]
                ),
            );
        }

        for &index in &present {
            db.queue_round(
                &self.session_id,
                self.round_no,
                self.roster[index].name,
                self.round_scores[index],
                Some(index) == winner,
            );
        }
    }

    fn next_break_after_round(&mut self, db: &mut LanDb) {
        match self.round_no {
            1 => self.begin_dodgeball(db),
            2 => self.begin_meal(db),
            3 => self.begin_break(4, db),
            4 => self.begin_break(5, db),
            _ => self.begin_packup(db),
        }
    }

    fn begin_dodgeball(&mut self, db: &mut LanDb) {
        self.scene = Scene::Dodgeball;
        self.scene_elapsed = 0.0;
        self.scene_epoch += 1;
        self.dodgeball_timer = 14.0;
        self.dodgeball_throws = 0;
        self.dodgeball_throw_flash = 0.0;
        self.beers += 1;
        self.dialogue =
            "Early break. Dodgeballs outside, beers waiting inside. SPACE to throw.".into();
        self.callout = "OUTSIDE. DODGEBALL. NOW.".into();
        self.callout_timer = 3.0;
        db.queue_phase(&self.session_id, "dodgeball");
        db.queue_log(
            &self.session_id,
            "dodgeball",
            "The first break becomes a dodgeball match in the backyard.",
        );
    }

    fn begin_meal(&mut self, db: &mut LanDb) {
        self.scene = Scene::Meal;
        self.scene_elapsed = 0.0;
        self.scene_epoch += 1;
        self.beers += 1;
        self.dialogue = format!(
            "Ten hours after it went on, the massaman beef is rich, warm and properly spicy. {} serves it with rice and roti.",
            self.host_name()
        );
        self.callout = "MASSAMAN BEEF CURRY / 10 HOURS SLOW COOKED".into();
        self.callout_timer = 6.0;
        db.queue_phase(&self.session_id, "meal");
        db.queue_log(
            &self.session_id,
            "meal",
            "The host serves the massaman beef curry slow-cooked for ten hours.",
        );
    }

    fn begin_late_arrival(&mut self, db: &mut LanDb) {
        self.scene = Scene::LateArrival;
        self.scene_elapsed = 0.0;
        self.scene_epoch += 1;
        if let Some(index) = self.late_index() {
            self.roster[index].present = false;
            self.roster[index].set_up = false;
            self.late_name = self.roster[index].name.to_owned();
        }
        self.dialogue = format!(
            "Halfway through the night: headlights. {} is walking in with a PC under one arm and regrets under the other.",
            self.late_name
        );
        self.callout = "THE LATE ONE ARRIVES".into();
        self.callout_timer = 3.0;
        db.queue_phase(&self.session_id, "late-arrival");
        db.queue_log(
            &self.session_id,
            "late-arrival",
            &format!("{} arrives halfway through the night.", self.late_name),
        );
    }

    fn begin_break(&mut self, next_round: u32, db: &mut LanDb) {
        self.scene = Scene::Break;
        self.scene_elapsed = 0.0;
        self.scene_epoch += 1;
        self.break_next_round = next_round;
        self.beers += 1;
        self.dialogue = "Beers open. The dodgeball incident gets re-litigated with fresh confidence and zero evidence.".into();
        self.callout = "BEER BREAK".into();
        self.callout_timer = 2.5;
        db.queue_phase(&self.session_id, "break");
        db.queue_log(
            &self.session_id,
            "break",
            "Beer break. The group talks about dodgeball again.",
        );
    }

    fn begin_packup(&mut self, db: &mut LanDb) {
        self.scene = Scene::Packup;
        self.scene_elapsed = 0.0;
        self.scene_epoch += 1;
        self.dialogue = "Keyboards into bags, monitors under arms, powerboards unplugged. The warm hum of the LAN fades.".into();
        self.callout = "LAST ORDERS / PACK UP".into();
        self.callout_timer = 3.0;
        db.queue_phase(&self.session_id, "packup");
        db.queue_log(
            &self.session_id,
            "packup",
            "The crew starts packing down their setups and heading home.",
        );
    }

    fn begin_results(&mut self, db: &mut LanDb) {
        self.scene = Scene::Results;
        self.scene_elapsed = 0.0;
        self.scene_epoch += 1;
        self.round_playing = false;
        db.queue_close(&self.session_id);
    }

    pub fn scoreboard(&self) -> Vec<(&str, u32)> {
        let mut scores: Vec<(&str, u32)> = self
            .roster
            .iter()
            .filter(|member| member.is_attending())
            .map(|member| (member.name, member.score))
            .collect();
        scores.sort_by_key(|(_, score)| std::cmp::Reverse(*score));
        scores
    }

    pub fn final_scoreboard(&self) -> String {
        self.scoreboard()
            .into_iter()
            .enumerate()
            .map(|(place, (name, score))| format!("{}. {:<6} {:>5}", place + 1, name, score))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn champion(&self) -> Option<&str> {
        self.scoreboard().first().map(|(name, _)| *name)
    }

    pub fn title_text(&self) -> String {
        let selected = self
            .roster
            .get(self.player_index)
            .map(|member| member.name)
            .unwrap_or("Waz");
        format!(
            "S L A N D E R\n\
             a LAN night simulator\n\n\
             You are: {role} / {selected}     Crew size: {crew}   (LEFT / RIGHT)\n\
             {breakdown}\n\n\
             UP / DOWN choose character\n\
             ENTER starts the night\n\n\
             The curry needs ten hours. The powerboards need\n\
             to be off the floor. The crew needs somewhere to sit.\n\
             Get all of that done before the first knock.",
            role = self.role.label(),
            selected = selected,
            crew = self.crew_size,
            breakdown = self.menu_guest_breakdown(),
        )
    }

    pub fn results_text(&self) -> String {
        let champion = self.champion().unwrap_or("nobody");
        let missing = if self.missing_name.is_empty() {
            "Everyone showed.".to_string()
        } else {
            format!(
                "{} never showed. The empty chair remains undefeated.",
                self.missing_name
            )
        };
        format!(
            "N I G H T   O V E R\n\n{}\n\n\
             Champion of the LAN: {}\n\
             {}\n\
             {} beers. Five rounds. One bowl of massaman left.\n\n\
             ENTER  run it back\n\
             ESC    go to bed",
            self.final_scoreboard(),
            champion,
            missing,
            self.beers,
        )
    }

    pub fn dialogue_for_ui(&self) -> String {
        let mut lines = Vec::new();
        match self.scene {
            Scene::Prep if self.role == Role::Host && !self.prep_complete => {
                lines.push(self.prep_task_label());
                lines.push(self.dialogue.clone());
                lines.push("WASD move  /  E interact at the glowing marker".into());
            }
            Scene::Prep if self.role == Role::Guest && !self.prep_complete => {
                lines.push("HOST CAM: the curry and the loungeroom are being sorted.".into());
            }
            Scene::Arrivals => {
                if self.arrival.stage == ArrivalStage::Greeting {
                    let guest = self.active_guest_name().unwrap_or("them");
                    if self.role == Role::Host {
                        lines.push(format!(
                            "{guest} is at the door. Walk close and press E to greet."
                        ));
                    } else {
                        lines.push(format!(
                            "{guest} knocks. {} gets the door.",
                            self.host_name()
                        ));
                    }
                } else if self.arrival.stage == ArrivalStage::Done {
                    lines.push(format!(
                        "The last chair stays empty. {} never showed. Rude. More curry for us.",
                        self.missing_name
                    ));
                }
            }
            Scene::Round => {
                if self.round_playing {
                    lines.push(self.dialogue.clone());
                } else if let Some(winner) = self.round_winner {
                    lines.push(format!(
                        "{} wins round {}. Press ENTER for the next thing.",
                        self.roster[winner].name, self.round_no
                    ));
                }
            }
            Scene::Dodgeball => {
                lines.push(self.dialogue.clone());
                lines.push(format!(
                    "Dodgeball throws: {}   Beers: {}",
                    self.dodgeball_throws, self.beers
                ));
            }
            Scene::Meal
            | Scene::LateArrival
            | Scene::Break
            | Scene::Packup
            | Scene::Results
            | Scene::Title
            | Scene::Prep => lines.push(self.dialogue.clone()),
        }
        lines.join("\n")
    }

    pub fn controls_for_ui(&self) -> &'static str {
        match self.scene {
            Scene::Title => "UP/DOWN character  LEFT/RIGHT crew  ENTER start",
            Scene::Prep if self.role == Role::Host => "WASD move  E interact",
            Scene::Prep => "The host has this covered.",
            Scene::Arrivals if self.role == Role::Host => "WASD move  E greet at the door",
            Scene::Arrivals => "The host has the door.",
            Scene::Round if self.round_playing => "Type the key combo. Wrong key resets it.",
            Scene::Round => "ENTER continue",
            Scene::Dodgeball => "WASD move  SPACE throw  ENTER head inside",
            Scene::Meal => "ENTER skip the montage",
            Scene::LateArrival => "ENTER get back to the PCs",
            Scene::Break => "SPACE sip  ENTER back to the PCs",
            Scene::Packup => "ENTER finish the night",
            Scene::Results => "ENTER another night  ESC quit",
        }
    }

    pub fn round_lead_line(&self) -> String {
        match self.scene {
            Scene::Round if self.round_playing => {
                let player_score = self
                    .round_scores
                    .get(self.player_index)
                    .copied()
                    .unwrap_or(0);
                format!(
                    "ROUND {}/{}   {:>2}s   YOU {}",
                    self.round_no,
                    TOTAL_ROUNDS,
                    self.round_timer.ceil() as u32,
                    player_score
                )
            }
            Scene::Round => format!("ROUND {}/{} // RESULT", self.round_no, TOTAL_ROUNDS),
            Scene::Prep => format!("PREP {}/8", (self.prep_step + 1).min(8)),
            Scene::Arrivals => format!(
                "DOORBELLS / {} INSIDE",
                self.roster.iter().filter(|member| member.present).count()
            ),
            Scene::Dodgeball => format!("BREAK / {} THROWS", self.dodgeball_throws),
            Scene::Meal => "BREAK / CURRY SERVED".into(),
            Scene::LateArrival => "HALFWAY / LATE ARRIVAL".into(),
            Scene::Break => format!("BREAK / BEER {}", self.beers),
            Scene::Packup => "PACKING DOWN".into(),
            Scene::Title | Scene::Results => String::new(),
        }
    }

    pub fn leaderboard_text(&self) -> String {
        match self.scene {
            Scene::Round => {
                let mut scores: Vec<(&str, u32)> = self
                    .roster
                    .iter()
                    .enumerate()
                    .filter(|(_, member)| member.present)
                    .map(|(index, member)| (member.name, self.round_scores[index]))
                    .collect();
                scores.sort_by_key(|(_, score)| std::cmp::Reverse(*score));
                let scores = scores
                    .into_iter()
                    .map(|(name, score)| format!("{name} {score}"))
                    .collect::<Vec<_>>()
                    .join("   ");
                if self.round_playing {
                    format!("LIVE SCORES   {scores}")
                } else {
                    format!("ROUND SCORES   {scores}")
                }
            }
            Scene::Break | Scene::Meal | Scene::Packup => {
                let scores = self
                    .scoreboard()
                    .into_iter()
                    .map(|(name, score)| format!("{name} {score}"))
                    .collect::<Vec<_>>()
                    .join("   ");
                format!("STANDINGS   {scores}")
            }
            _ => String::new(),
        }
    }
}

fn make_roster(crew_size: u32) -> Vec<Member> {
    const NAMES: [&str; 8] = [
        "Waz", "Bec", "Damo", "Jords", "Tash", "Kez", "Macca", "Nads",
    ];
    const HAIRS: [Hair; 8] = [
        Hair::SidePart,
        Hair::Bob,
        Hair::Mullet,
        Hair::Spiky,
        Hair::Long,
        Hair::Curly,
        Hair::Buzz,
        Hair::TopKnot,
    ];
    const SKILLS: [f32; 8] = [0.55, 0.72, 0.64, 0.91, 0.48, 0.83, 0.6, 0.77];
    let crew = crew_size.clamp(MIN_CREW, MAX_CREW) as usize;

    NAMES
        .iter()
        .zip(HAIRS)
        .zip(SKILLS)
        .enumerate()
        .map(|(index, ((name, hair), skill))| {
            let arrival = if index == 0 {
                ArrivalKind::Host
            } else if index < crew.saturating_sub(2) {
                ArrivalKind::OnTime
            } else if index == crew.saturating_sub(2) {
                ArrivalKind::Late
            } else if index == crew - 1 {
                ArrivalKind::NoShow
            } else {
                ArrivalKind::Bench
            };
            Member {
                name,
                hair,
                arrival,
                present: false,
                set_up: false,
                score: 0,
                skill,
            }
        })
        .collect()
}

pub struct LanNightPlugin;

impl Plugin for LanNightPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LanNight>()
            .init_resource::<LanDb>()
            .add_systems(
                Startup,
                (
                    crate::net::setup_db,
                    crate::world::setup_world,
                    crate::ui::setup_ui,
                ),
            )
            .add_systems(
                Update,
                (
                    (
                        tick_scene,
                        crate::net::poll_db,
                        title_and_results_input,
                        crate::world::player_movement,
                        prep_system,
                        arrival_system,
                        round_system,
                        cutscene_system,
                    )
                        .chain(),
                    (
                        crate::world::dodgeball_input,
                        crate::world::layout_for_scene,
                        crate::world::sync_layers,
                        crate::world::sync_characters,
                        crate::world::sync_faces,
                        crate::world::sync_table,
                        crate::world::sync_prep_marker,
                        crate::world::sync_room_props,
                    )
                        .chain(),
                    (
                        crate::world::animate_steam,
                        crate::world::animate_hands,
                        crate::world::sync_headphones,
                        crate::world::sync_equipment,
                        crate::world::sync_selection_ring,
                        crate::world::move_balls,
                        crate::ui::update_ui,
                    )
                        .chain(),
                )
                    .chain(),
            );
    }
}

fn tick_scene(time: Res<Time>, mut game: ResMut<LanNight>) {
    let dt = time.delta_secs();
    game.scene_elapsed += dt;
    game.combo_flash = (game.combo_flash - dt).max(0.0);
    game.dodgeball_throw_flash = (game.dodgeball_throw_flash - dt).max(0.0);
    if game.callout_timer > 0.0 {
        game.callout_timer = (game.callout_timer - dt).max(0.0);
        if game.callout_timer == 0.0 {
            game.callout.clear();
        }
    }
}

fn title_and_results_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<LanNight>,
    mut db: ResMut<LanDb>,
    mut exit: EventWriter<AppExit>,
) {
    match game.scene {
        Scene::Title => {
            let mut changed = false;
            if keys.just_pressed(KeyCode::ArrowLeft) {
                game.crew_size = game.crew_size.saturating_sub(1).max(MIN_CREW);
                changed = true;
            }
            if keys.just_pressed(KeyCode::ArrowRight) {
                game.crew_size = (game.crew_size + 1).min(MAX_CREW);
                changed = true;
            }
            if keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::Tab) {
                game.cycle_player(-1);
            }
            if keys.just_pressed(KeyCode::ArrowDown) {
                game.cycle_player(1);
            }
            if changed {
                game.reconfigure();
            }
            if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) {
                game.start_night(&mut db);
            }
            if keys.just_pressed(KeyCode::Escape) {
                exit.write(AppExit::Success);
            }
        }
        Scene::Results => {
            if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) {
                game.return_to_title();
            }
            if keys.just_pressed(KeyCode::Escape) {
                exit.write(AppExit::Success);
            }
        }
        _ => {}
    }
}

fn prep_system(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<LanNight>,
    mut db: ResMut<LanDb>,
    characters: Query<(&Character, &Transform)>,
) {
    if game.scene != Scene::Prep {
        return;
    }

    if game.prep_complete {
        game.prep_done_timer += time.delta_secs();
        if game.prep_done_timer > 4.5 {
            game.begin_arrivals(&mut db);
        }
        return;
    }

    if game.role == Role::Guest {
        game.auto_prep_timer += time.delta_secs();
        while game.auto_prep_timer > 0.7 && !game.prep_complete {
            game.auto_prep_timer -= 0.7;
            complete_prep_step(&mut game, &mut db);
        }
        return;
    }

    let Some(target) = game.prep_target() else {
        return;
    };
    let player_pos = characters
        .iter()
        .find(|(character, _)| character.0 == game.player_index)
        .map(|(_, transform)| transform.translation.truncate())
        .unwrap_or(MEETING_POS);
    let close = player_pos.distance(target) < 105.0;

    if keys.just_pressed(KeyCode::KeyE) {
        if close {
            complete_prep_step(&mut game, &mut db);
        } else {
            game.dialogue = format!(
                "Not close enough. Follow the amber marker: {}.",
                game.next_task().map(|task| task.title).unwrap_or("")
            );
        }
    }
}

fn complete_prep_step(game: &mut LanNight, db: &mut LanDb) {
    if game.prep_complete {
        return;
    }
    let target = game.prep_target();
    let step = game.prep_step;
    let (message, phase) = match step {
        0 => {
            game.curry_started = true;
            (
                "Curry on. Beef, coconut, tamarind, roasted peanuts, chilli. Ten hours on low.",
                "prep",
            )
        }
        1 => {
            game.carrying_table = true;
            (
                "Table lifted. Bump it through the doorway and into the loungeroom.",
                "prep",
            )
        }
        2 => {
            game.carrying_table = false;
            (
                "Table placed. Plenty of room for elbows, beers and nervous mice.",
                "prep",
            )
        }
        3 => (
            "Powerboard #1 recovered from the shelf. No daisy chains in this house.",
            "prep",
        ),
        4 => (
            "Powerboard #1 plugged into the wall. Six spare sockets, zero cable spaghetti.",
            "prep",
        ),
        5 => (
            "Powerboard #2 recovered. The load-bearing ethernet years are over.",
            "prep",
        ),
        6 => (
            "Powerboard #2 live. Every desk has clean power and a clear path.",
            "prep",
        ),
        _ => {
            game.roster[0].set_up = true;
            (
                "Host rig connected: monitor, tower, keyboard, mouse, headset. Curry is still bubbling.",
                "prep",
            )
        }
    };

    game.prep_step += 1;
    for member in &mut game.roster {
        if member.arrival == ArrivalKind::Host {
            member.present = true;
        }
    }
    if let Some(target) = target {
        game.callout = format!("DONE // {}", game.prep_task_label());
        game.callout_timer = 1.4;
        let _ = target;
    }

    db.queue_log(&game.session_id, phase, message);

    if game.prep_step >= PREP_TASKS.len() {
        game.prep_complete = true;
        game.prep_done_timer = 0.0;
        game.roster[0].set_up = true;
        game.callout = "TEN HOURS LATER...".into();
        game.callout_timer = 4.5;
        game.dialogue =
            "The curry has had ten hours. The table is in. Power is safe. The crew is about to arrive."
                .into();
        db.queue_log(
            &game.session_id,
            "prep",
            "Prep complete: ten-hour massaman curry, table, powerboards and the host rig.",
        );
    } else {
        game.dialogue = message.into();
    }
}

fn arrival_system(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<LanNight>,
    mut db: ResMut<LanDb>,
    characters: Query<(&Character, &Transform)>,
) {
    if game.scene != Scene::Arrivals {
        return;
    }
    let dt = time.delta_secs();

    match game.arrival.stage {
        ArrivalStage::Waiting => {
            game.arrival.timer -= dt;
            if game.arrival.timer <= 0.0 {
                if let Some(index) = game.arrival.queue.get(game.arrival.next).copied() {
                    game.arrival.guest = Some(index);
                    game.arrival.greeted = false;
                    game.arrival.stage = ArrivalStage::Entering;
                    game.arrival.timer = 0.0;
                    game.arrival.walk_progress = 0.0;
                    game.roster[index].present = true;
                    let name = game.roster[index].name;
                    game.dialogue =
                        format!("{name} is coming up the driveway with a monitor under one arm.");
                } else {
                    game.arrival.stage = ArrivalStage::Done;
                    game.arrival.timer = 0.0;
                    game.dialogue = format!(
                        "That is everyone who is coming. {} never showed. The spare chair stays empty.",
                        game.missing_name
                    );
                    db.queue_log(
                        &game.session_id,
                        "arrivals",
                        &format!("{} never showed up.", game.missing_name),
                    );
                }
            }
        }
        ArrivalStage::Entering => {
            game.arrival.timer += dt;
            if game.arrival.timer > 1.0 {
                game.arrival.stage = ArrivalStage::Greeting;
                game.arrival.timer = 0.0;
                if let Some(index) = game.arrival.guest {
                    let name = game.roster[index].name;
                    game.dialogue =
                        format!("{name} knocks. The host is expected to do the door thing.");
                    db.queue_log(
                        &game.session_id,
                        "arrivals",
                        &format!("{name} knocks at the front door."),
                    );
                }
            }
        }
        ArrivalStage::Greeting => {
            game.arrival.timer += dt;
            let mut greet = false;
            if game.role == Role::Host {
                let player_pos = characters
                    .iter()
                    .find(|(character, _)| character.0 == game.player_index)
                    .map(|(_, transform)| transform.translation.truncate())
                    .unwrap_or(MEETING_POS);
                let close = player_pos.distance(DOOR_POS) < 145.0;
                greet = close && keys.just_pressed(KeyCode::KeyE);
                if !greet && game.arrival.timer > 18.0 {
                    greet = true;
                }
            } else if game.arrival.timer > 2.0 {
                greet = true;
            }

            if greet {
                let Some(index) = game.arrival.guest else {
                    return;
                };
                let name = game.roster[index].name;
                game.arrival.stage = ArrivalStage::Walking;
                game.arrival.timer = 0.0;
                game.arrival.walk_progress = 0.0;
                game.arrival.greeted = true;
                game.dialogue = if game.role == Role::Host {
                    format!("Host: {name}! Get in. Leave the shoes, bring the monitor.")
                } else {
                    format!("Host: {name}! Get in. There is curry later.")
                };
                db.queue_log(
                    &game.session_id,
                    "arrivals",
                    &format!("The host greets {name} at the door."),
                );
            }
        }
        ArrivalStage::Walking => {
            game.arrival.timer += dt;
            game.arrival.walk_progress = (game.arrival.timer / 1.7).clamp(0.0, 1.0);
            if game.arrival.walk_progress >= 1.0 {
                game.arrival.stage = ArrivalStage::Settling;
                game.arrival.timer = 0.0;
                if let Some(index) = game.arrival.guest {
                    game.roster[index].set_up = true;
                    game.dialogue = format!(
                        "{} takes their seat. Monitor, tower, keyboard, mouse and headset: all plugged in.",
                        game.roster[index].name
                    );
                    db.queue_log(
                        &game.session_id,
                        "arrivals",
                        &format!(
                            "{} sets up their rig and plugs in.",
                            game.roster[index].name
                        ),
                    );
                }
            }
        }
        ArrivalStage::Settling => {
            game.arrival.timer += dt;
            if game.arrival.timer > 1.3 {
                game.arrival.guest = None;
                game.arrival.next += 1;
                if game.arrival.next < game.arrival.queue.len() {
                    game.arrival.stage = ArrivalStage::Waiting;
                    game.arrival.timer = 0.8;
                    game.dialogue = "Another set of headlights. Another knock.".into();
                } else {
                    game.arrival.stage = ArrivalStage::Done;
                    game.arrival.timer = 0.0;
                }
            }
        }
        ArrivalStage::Done => {
            game.arrival.timer += dt;
            if game.arrival.timer > 4.2 {
                game.begin_round(1, &mut db);
            }
        }
    }
}

fn round_system(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<LanNight>,
    mut db: ResMut<LanDb>,
) {
    if game.scene != Scene::Round {
        return;
    }
    let dt = time.delta_secs();

    if game.round_playing {
        game.round_timer -= dt;

        for code in keys.get_just_pressed() {
            if let Some(combo_key) = ComboKey::from_keycode(*code) {
                game.press_combo_key(combo_key);
            }
        }

        game.round_tick += dt;
        while game.round_tick >= 0.5 {
            game.round_tick -= 0.5;
            for index in 0..game.roster.len() {
                if index == game.player_index || !game.roster[index].present {
                    continue;
                }
                let skill = game.roster[index].skill;
                let roll = game.random() % 100;
                if roll < 55 {
                    let gain = 35 + (skill * 45.0) as u32 + (game.random() % 40) as u32;
                    game.round_scores[index] += gain;
                }
            }
        }

        if game.round_no == 4 && !game.nek_plek_shown && game.round_timer < ROUND_SECONDS - 8.0 {
            game.nek_plek_shown = true;
            game.callout = "NEK PLEK!!!".into();
            game.callout_timer = 2.8;
            game.dialogue =
                "Every person in the room screams NEK PLEK at the exact same monitor.".into();
            db.queue_nek_plek(&game.session_id);
        }

        if game.round_timer <= 0.0 {
            game.finish_round(&mut db);
        }
    } else {
        game.round_result_timer -= dt;
        let skip = keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space);
        if game.round_result_timer <= 0.0
            || (skip && game.round_result_timer < ROUND_RESULT_SECONDS - 1.5)
        {
            game.next_break_after_round(&mut db);
        }
    }
}

fn cutscene_system(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<LanNight>,
    mut db: ResMut<LanDb>,
) {
    let dt = time.delta_secs();
    match game.scene {
        Scene::Dodgeball => {
            game.dodgeball_timer -= dt;
            if game.dodgeball_timer <= 0.0
                || (keys.just_pressed(KeyCode::Enter) && game.scene_elapsed > 2.0)
            {
                game.begin_round(2, &mut db);
            }
        }
        Scene::Meal => {
            if (keys.just_pressed(KeyCode::Enter) && game.scene_elapsed > 2.0)
                || game.scene_elapsed > 10.0
            {
                game.dialogue = "Bowls down. The late one is finally here. Back to the PCs.".into();
                game.begin_late_arrival(&mut db);
            }
        }
        Scene::Break => {
            let continue_now = keys.just_pressed(KeyCode::Enter)
                || keys.just_pressed(KeyCode::Space)
                || game.scene_elapsed > 11.0;
            if continue_now && game.scene_elapsed > 2.0 {
                let next_round = game.break_next_round;
                game.begin_round(next_round, &mut db);
            }
        }
        Scene::LateArrival => {
            if game.scene_elapsed > 1.2
                && let Some(index) = game.late_index()
                && !game.roster[index].present
            {
                game.roster[index].present = true;
                game.dialogue = format!(
                    "{}: Sorry! Traffic. Monitor got cold. Do not ask.",
                    game.late_name
                );
            }
            if game.scene_elapsed > 4.8
                && let Some(index) = game.late_index()
                && !game.roster[index].set_up
            {
                game.roster[index].set_up = true;
                game.callout = format!("{} IS FINALLY SET UP", game.late_name.to_uppercase());
                game.callout_timer = 2.0;
                game.dialogue = format!(
                    "{} finds a chair, plugs in and joins the next round.",
                    game.late_name
                );
                db.queue_log(
                    &game.session_id,
                    "late-arrival",
                    &format!("{} finally has a rig running.", game.late_name),
                );
            }
            if game.scene_elapsed > 9.0
                || (keys.just_pressed(KeyCode::Enter) && game.scene_elapsed > 5.2)
            {
                game.begin_round(3, &mut db);
            }
        }
        Scene::Packup
            if game.scene_elapsed > 10.0
                || (keys.just_pressed(KeyCode::Enter) && game.scene_elapsed > 3.0) =>
        {
            game.begin_results(&mut db);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roster_matches_the_night_math() {
        for crew_size in MIN_CREW..=MAX_CREW {
            let roster = make_roster(crew_size);
            let on_time = roster
                .iter()
                .filter(|member| member.arrival == ArrivalKind::OnTime)
                .count();
            let late = roster
                .iter()
                .filter(|member| member.arrival == ArrivalKind::Late)
                .count();
            let absent = roster
                .iter()
                .filter(|member| member.arrival == ArrivalKind::NoShow)
                .count();

            assert_eq!(on_time + late, crew_size as usize - 2);
            assert_eq!(late, 1);
            assert_eq!(absent, 1);
            assert!(on_time >= 1);
        }
    }

    #[test]
    fn every_roster_character_has_a_distinct_hairstyle() {
        let roster = make_roster(MAX_CREW);
        let mut seen = Vec::new();
        for member in roster {
            assert!(
                !seen.contains(&member.hair),
                "duplicate hairstyle for {}",
                member.name
            );
            seen.push(member.hair);
        }
    }

    #[test]
    fn completing_a_key_combo_scores_points() {
        let mut game = LanNight {
            scene: Scene::Round,
            round_playing: true,
            combo: vec![ComboKey::W, ComboKey::A, ComboKey::S, ComboKey::D],
            combo_progress: 0,
            ..default()
        };

        for key in [ComboKey::W, ComboKey::A, ComboKey::S, ComboKey::D] {
            game.press_combo_key(key);
        }

        assert!(game.round_scores[game.player_index] >= 120);
        assert_eq!(game.combo_progress, 0);
    }

    #[test]
    fn a_bad_key_resets_the_current_combo() {
        let mut game = LanNight {
            scene: Scene::Round,
            round_playing: true,
            combo: vec![ComboKey::Q, ComboKey::E, ComboKey::R],
            combo_progress: 0,
            ..default()
        };

        game.press_combo_key(ComboKey::Q);
        assert_eq!(game.combo_progress, 1);
        game.press_combo_key(ComboKey::W);
        assert_eq!(game.combo_progress, 0);
    }

    #[test]
    fn title_character_selection_only_covers_host_and_on_time_guests() {
        let mut game = LanNight::default();
        game.reconfigure();
        assert_eq!(game.player_index, 0);
        assert_eq!(game.role, Role::Host);

        game.cycle_player(1);
        assert_eq!(game.player_index, 1);
        assert_eq!(game.role, Role::Guest);
        assert_eq!(game.player_name(), "Bec");

        // Cycle through the remaining on-time guests and wrap back to the host.
        for _ in 0..game.on_time_count() {
            game.cycle_player(1);
            assert_ne!(game.roster[game.player_index].arrival, ArrivalKind::Late);
            assert_ne!(game.roster[game.player_index].arrival, ArrivalKind::NoShow);
        }
        assert_eq!(game.player_index, 0);
        assert_eq!(game.role, Role::Host);
    }

    #[test]
    fn shrinking_the_crew_keeps_the_selection_valid() {
        let mut game = LanNight::default();
        game.reconfigure();
        game.cycle_player(1);
        game.cycle_player(1);
        game.cycle_player(1);
        assert_eq!(game.role, Role::Guest);

        game.crew_size = MIN_CREW;
        game.reconfigure();
        assert!(matches!(game.role, Role::Host | Role::Guest));
        assert_ne!(game.roster[game.player_index].arrival, ArrivalKind::Late);
        assert_ne!(game.roster[game.player_index].arrival, ArrivalKind::NoShow);
    }

    #[test]
    fn the_late_guest_is_not_present_until_their_scene() {
        let mut game = LanNight::default();
        game.reconfigure();
        let late = game.late_index().expect("late guest");
        assert!(!game.roster[late].present);
        assert_eq!(game.late_name, game.roster[late].name);
    }

    #[test]
    fn a_full_night_reaches_the_results_screen() {
        let mut game = LanNight::default();
        game.reconfigure();
        game.session_id = "test-night".into();
        let mut db = LanDb::default();

        for member in &mut game.roster {
            if member.is_attending() {
                member.present = true;
                member.set_up = true;
            }
        }

        game.begin_round_impl(1, &mut db);
        game.round_scores[game.player_index] = 500;
        game.finish_round(&mut db);
        assert_eq!(game.scene, Scene::Round);
        assert!(game.round_winner.is_some());
        game.next_break_after_round(&mut db);
        assert_eq!(game.scene, Scene::Dodgeball);

        game.begin_round_impl(2, &mut db);
        game.finish_round(&mut db);
        game.next_break_after_round(&mut db);
        assert_eq!(game.scene, Scene::Meal);

        game.begin_late_arrival(&mut db);
        let late = game.late_index().expect("late guest");
        game.roster[late].present = true;
        game.roster[late].set_up = true;
        game.begin_round_impl(3, &mut db);
        game.finish_round(&mut db);
        game.next_break_after_round(&mut db);
        assert_eq!(game.scene, Scene::Break);

        game.begin_round_impl(4, &mut db);
        game.finish_round(&mut db);
        game.next_break_after_round(&mut db);
        assert_eq!(game.scene, Scene::Break);

        game.begin_round_impl(5, &mut db);
        game.finish_round(&mut db);
        game.next_break_after_round(&mut db);
        assert_eq!(game.scene, Scene::Packup);

        game.begin_results(&mut db);
        assert_eq!(game.scene, Scene::Results);
        assert!(!game.final_scoreboard().is_empty());
        assert!(game.champion().is_some());
    }
}
