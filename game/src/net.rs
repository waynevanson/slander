//! Optional SpacetimeDB bridge.
//!
//! The game stays fully playable if the database is down. Every write is
//! queued and flushed once the SDK reports a live connection.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[cfg(not(target_arch = "wasm32"))]
use std::thread;

use bevy::platform::time::Instant;
use bevy::prelude::*;
use spacetimedb_sdk::DbContext;

use crate::module_bindings::{
    DbConnection, close_night, create_night, log_event, record_round, register_attendee,
    scream_nek_plek, set_phase,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DbStatus {
    Connecting,
    Online,
    Offline,
}

impl DbStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Connecting => "DB CONNECTING",
            Self::Online => "DB LIVE",
            Self::Offline => "DB OFFLINE",
        }
    }
}

pub enum DbCommand {
    CreateNight {
        session_id: String,
        title: String,
        host_name: String,
        seed: u64,
        crew_size: u32,
    },
    RegisterAttendee {
        session_id: String,
        name: String,
        hairstyle: String,
        role: String,
    },
    SetPhase {
        session_id: String,
        phase: String,
    },
    LogEvent {
        session_id: String,
        phase: String,
        message: String,
    },
    RecordRound {
        session_id: String,
        round_no: u32,
        player_name: String,
        score: u32,
        won: bool,
    },
    ScreamNekPlek {
        session_id: String,
    },
    CloseNight {
        session_id: String,
    },
}

type DbReceiver = Mutex<Receiver<Result<Arc<DbConnection>, String>>>;

#[derive(Resource)]
pub struct LanDb {
    pub status: DbStatus,
    pub db_name: String,
    pub host: String,
    connection: Option<Arc<DbConnection>>,
    receiver: Option<DbReceiver>,
    connected: Arc<AtomicBool>,
    connect_error: Arc<Mutex<Option<String>>>,
    pending: VecDeque<DbCommand>,
    retry_at: Instant,
}

impl Default for LanDb {
    fn default() -> Self {
        let (host, db_name) = db_config();
        Self {
            status: DbStatus::Connecting,
            db_name,
            host,
            connection: None,
            receiver: None,
            connected: Arc::new(AtomicBool::new(false)),
            connect_error: Arc::new(Mutex::new(None)),
            pending: VecDeque::new(),
            retry_at: Instant::now() + Duration::from_secs(5),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn db_config() -> (String, String) {
    (
        std::env::var("SPACETIMEDB_HOST").unwrap_or_else(|_| "http://127.0.0.1:3000".into()),
        std::env::var("SPACETIMEDB_DB_NAME").unwrap_or_else(|_| "lan-night".into()),
    )
}

/// Web builds configure the database through query parameters, e.g.
/// `?db_host=wss://db.example.com&db_name=lan-night`. Both default to the
/// local development server, which keeps the game offline when it is absent.
#[cfg(target_arch = "wasm32")]
fn db_config() -> (String, String) {
    let mut host = "http://127.0.0.1:3000".to_string();
    let mut db_name = "lan-night".to_string();

    if let Some(params) = web_sys::window()
        .and_then(|window| window.location().search().ok())
        .and_then(|search| web_sys::UrlSearchParams::new_with_str(&search).ok())
    {
        if let Some(value) = params.get("db_host").filter(|value| !value.is_empty()) {
            host = value;
        }
        if let Some(value) = params.get("db_name").filter(|value| !value.is_empty()) {
            db_name = value;
        }
    }

    (host, db_name)
}

impl LanDb {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn start_connection_thread(&mut self) {
        if self.receiver.is_some() || self.connection.is_some() {
            return;
        }

        let (sender, receiver) = mpsc::channel();
        self.receiver = Some(Mutex::new(receiver));

        let host = self.host.clone();
        let db_name = self.db_name.clone();
        let connected = self.connected.clone();
        let connect_error = self.connect_error.clone();

        thread::Builder::new()
            .name("spacetimedb-client".into())
            .spawn(move || {
                let connected_cb = connected.clone();
                let connect_error_cb = connect_error.clone();
                let disconnect_error_cb = connect_error.clone();
                let built = DbConnection::builder()
                    .with_uri(host)
                    .with_database_name(db_name)
                    .on_connect(move |_, _, _| {
                        connected_cb.store(true, Ordering::SeqCst);
                    })
                    .on_connect_error(move |_, error| {
                        *connect_error_cb.lock().expect("db error lock") =
                            Some(format!("{error:?}"));
                    })
                    .on_disconnect(move |_, error| {
                        *disconnect_error_cb.lock().expect("db error lock") = Some(match error {
                            Some(error) => format!("disconnected: {error:?}"),
                            None => "disconnected".into(),
                        });
                    })
                    .build();

                match built {
                    Ok(connection) => {
                        let connection = Arc::new(connection);
                        let _ = connection.subscription_builder().subscribe_to_all_tables();
                        let _ = sender.send(Ok(connection.clone()));
                        connection.run_threaded();
                    }
                    Err(error) => {
                        let _ = sender.send(Err(format!("{error:?}")));
                    }
                }
            })
            .expect("spacetime client thread");
    }

    #[cfg(target_arch = "wasm32")]
    pub fn start_connection_thread(&mut self) {
        if self.receiver.is_some() || self.connection.is_some() {
            return;
        }

        let (sender, receiver) = mpsc::channel();
        self.receiver = Some(Mutex::new(receiver));

        let host = self.host.clone();
        let db_name = self.db_name.clone();
        let connected = self.connected.clone();
        let connect_error = self.connect_error.clone();

        wasm_bindgen_futures::spawn_local(async move {
            let connected_cb = connected.clone();
            let connect_error_cb = connect_error.clone();
            let disconnect_error_cb = connect_error.clone();
            let built = DbConnection::builder()
                .with_uri(host)
                .with_database_name(db_name)
                .on_connect(move |_, _, _| {
                    connected_cb.store(true, Ordering::SeqCst);
                })
                .on_connect_error(move |_, error| {
                    *connect_error_cb.lock().expect("db error lock") = Some(format!("{error:?}"));
                })
                .on_disconnect(move |_, error| {
                    *disconnect_error_cb.lock().expect("db error lock") = Some(match error {
                        Some(error) => format!("disconnected: {error:?}"),
                        None => "disconnected".into(),
                    });
                })
                .build()
                .await;

            match built {
                Ok(connection) => {
                    let connection = Arc::new(connection);
                    let _ = connection.subscription_builder().subscribe_to_all_tables();
                    connection.run_background_task();
                    let _ = sender.send(Ok(connection));
                }
                Err(error) => {
                    let _ = sender.send(Err(format!("{error:?}")));
                }
            }
        });
    }

    pub fn poll(&mut self) {
        let now = Instant::now();
        if self.connection.is_none()
            && self.receiver.is_none()
            && self.status == DbStatus::Offline
            && now >= self.retry_at
        {
            *self.connect_error.lock().expect("db error lock") = None;
            self.start_connection_thread();
            self.status = DbStatus::Connecting;
            self.retry_at = now + Duration::from_secs(10);
        }

        if let Some(receiver) = &self.receiver {
            let result = receiver.lock().expect("db receiver lock").try_recv();
            if let Ok(result) = result {
                match result {
                    Ok(connection) => {
                        self.connection = Some(connection);
                        self.receiver = None;
                    }
                    Err(error) => {
                        self.status = DbStatus::Offline;
                        self.receiver = None;
                        self.retry_at = now + Duration::from_secs(8);
                        bevy::log::warn!(
                            "SpacetimeDB unavailable at {}: {}. Playing locally and retrying.",
                            self.host,
                            error
                        );
                    }
                }
            }
        }

        let error = self.connect_error.lock().expect("db error lock").clone();
        if let Some(error) = error {
            if self.status != DbStatus::Offline {
                bevy::log::warn!("SpacetimeDB connection error: {error}");
                self.retry_at = now + Duration::from_secs(8);
            }
            self.status = DbStatus::Offline;
            self.connection = None;
            self.connected.store(false, Ordering::SeqCst);
        } else if self.connected.load(Ordering::SeqCst) {
            self.status = DbStatus::Online;
        } else if self.connection.is_some() {
            self.status = DbStatus::Connecting;
        }

        if self.status == DbStatus::Online {
            self.flush();
        }
    }

    fn flush(&mut self) {
        let Some(connection) = &self.connection else {
            return;
        };

        while let Some(command) = self.pending.pop_front() {
            let result = match command {
                DbCommand::CreateNight {
                    session_id,
                    title,
                    host_name,
                    seed,
                    crew_size,
                } => connection
                    .reducers
                    .create_night(session_id, title, host_name, seed, crew_size),
                DbCommand::RegisterAttendee {
                    session_id,
                    name,
                    hairstyle,
                    role,
                } => connection
                    .reducers
                    .register_attendee(session_id, name, hairstyle, role),
                DbCommand::SetPhase { session_id, phase } => {
                    connection.reducers.set_phase(session_id, phase)
                }
                DbCommand::LogEvent {
                    session_id,
                    phase,
                    message,
                } => connection.reducers.log_event(session_id, phase, message),
                DbCommand::RecordRound {
                    session_id,
                    round_no,
                    player_name,
                    score,
                    won,
                } => {
                    connection
                        .reducers
                        .record_round(session_id, round_no, player_name, score, won)
                }
                DbCommand::ScreamNekPlek { session_id } => {
                    connection.reducers.scream_nek_plek(session_id)
                }
                DbCommand::CloseNight { session_id } => connection.reducers.close_night(session_id),
            };

            if let Err(error) = result {
                bevy::log::warn!("SpacetimeDB reducer send failed: {error:?}");
                self.status = DbStatus::Offline;
                break;
            }
        }
    }

    pub fn queue(&mut self, command: DbCommand) {
        if self.pending.len() >= 2048 {
            self.pending.pop_front();
        }
        self.pending.push_back(command);
    }

    pub fn queue_create(
        &mut self,
        session_id: &str,
        title: &str,
        host_name: &str,
        seed: u64,
        crew_size: u32,
    ) {
        self.queue(DbCommand::CreateNight {
            session_id: session_id.to_owned(),
            title: title.to_owned(),
            host_name: host_name.to_owned(),
            seed,
            crew_size,
        });
    }

    pub fn queue_attendee(&mut self, session_id: &str, name: &str, hairstyle: &str, role: &str) {
        self.queue(DbCommand::RegisterAttendee {
            session_id: session_id.to_owned(),
            name: name.to_owned(),
            hairstyle: hairstyle.to_owned(),
            role: role.to_owned(),
        });
    }

    pub fn queue_phase(&mut self, session_id: &str, phase: &str) {
        self.queue(DbCommand::SetPhase {
            session_id: session_id.to_owned(),
            phase: phase.to_owned(),
        });
    }

    pub fn queue_log(&mut self, session_id: &str, phase: &str, message: &str) {
        self.queue(DbCommand::LogEvent {
            session_id: session_id.to_owned(),
            phase: phase.to_owned(),
            message: message.to_owned(),
        });
    }

    pub fn queue_round(
        &mut self,
        session_id: &str,
        round_no: u32,
        player_name: &str,
        score: u32,
        won: bool,
    ) {
        self.queue(DbCommand::RecordRound {
            session_id: session_id.to_owned(),
            round_no,
            player_name: player_name.to_owned(),
            score,
            won,
        });
    }

    pub fn queue_nek_plek(&mut self, session_id: &str) {
        self.queue(DbCommand::ScreamNekPlek {
            session_id: session_id.to_owned(),
        });
    }

    pub fn queue_close(&mut self, session_id: &str) {
        self.queue(DbCommand::CloseNight {
            session_id: session_id.to_owned(),
        });
    }

    pub fn reconnect_hint(&self) -> String {
        match self.status {
            DbStatus::Offline => "offline run; start SpacetimeDB to persist".into(),
            DbStatus::Connecting => format!("connecting to {}", self.host),
            DbStatus::Online => format!("{} / {}", self.db_name, self.host),
        }
    }
}

pub fn setup_db(mut db: ResMut<LanDb>) {
    db.start_connection_thread();
}

pub fn poll_db(mut db: ResMut<LanDb>) {
    db.poll();
}
