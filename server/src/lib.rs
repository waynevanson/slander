//! Persistent record of a Slander LAN night.
//!
//! The game is offline-first, but when a SpacetimeDB instance is reachable it
//! mirrors the roster, phase, story beats and per-round scores here.

use spacetimedb::{ReducerContext, Table, Timestamp};

#[spacetimedb::table(accessor = night, public)]
pub struct Night {
    #[primary_key]
    pub session_id: String,
    pub title: String,
    pub host_name: String,
    pub seed: u64,
    pub crew_size: u32,
    pub phase: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[spacetimedb::table(accessor = attendee, public)]
pub struct Attendee {
    #[primary_key]
    pub key: String,
    pub session_id: String,
    pub name: String,
    pub hairstyle: String,
    pub role: String,
    pub score: u32,
    pub last_round: u32,
}

#[spacetimedb::table(accessor = round_result, public)]
pub struct RoundResult {
    #[primary_key]
    pub key: String,
    pub session_id: String,
    pub round_no: u32,
    pub player_name: String,
    pub score: u32,
    pub won: bool,
    pub recorded_at: Timestamp,
}

#[spacetimedb::table(accessor = story_event, public)]
pub struct StoryEvent {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub session_id: String,
    pub phase: String,
    pub message: String,
    pub created_at: Timestamp,
}

fn touch(ctx: &ReducerContext, session_id: &str, phase: &str) {
    if let Some(mut night) = ctx.db.night().session_id().find(session_id.to_owned()) {
        night.phase = phase.to_owned();
        night.updated_at = ctx.timestamp;
        ctx.db.night().session_id().update(night);
    }
}

fn log_story(ctx: &ReducerContext, session_id: &str, phase: &str, message: &str) {
    ctx.db.story_event().insert(StoryEvent {
        id: 0,
        session_id: session_id.to_owned(),
        phase: phase.to_owned(),
        message: message.to_owned(),
        created_at: ctx.timestamp,
    });
}

#[spacetimedb::reducer(init)]
pub fn init(_ctx: &ReducerContext) {
    log::info!("Slander LAN night module ready");
}

#[spacetimedb::reducer(client_connected)]
pub fn client_connected(ctx: &ReducerContext) {
    log::info!("client connected: {}", ctx.sender());
}

#[spacetimedb::reducer(client_disconnected)]
pub fn client_disconnected(ctx: &ReducerContext) {
    log::info!("client disconnected: {}", ctx.sender());
}

/// Create a new night. Safe to call more than once with the same id.
#[spacetimedb::reducer]
pub fn create_night(
    ctx: &ReducerContext,
    session_id: String,
    title: String,
    host_name: String,
    seed: u64,
    crew_size: u32,
) {
    if ctx
        .db
        .night()
        .session_id()
        .find(session_id.clone())
        .is_some()
    {
        log_story(
            ctx,
            &session_id,
            "prep",
            "Night already exists; reusing the session.",
        );
        return;
    }

    ctx.db.night().insert(Night {
        session_id: session_id.clone(),
        title,
        host_name: host_name.clone(),
        seed,
        crew_size,
        phase: "prep".to_owned(),
        created_at: ctx.timestamp,
        updated_at: ctx.timestamp,
    });

    ctx.db.attendee().insert(Attendee {
        key: format!("{session_id}:{host_name}"),
        session_id: session_id.clone(),
        name: host_name.clone(),
        hairstyle: "host".to_owned(),
        role: "host".to_owned(),
        score: 0,
        last_round: 0,
    });

    log_story(
        ctx,
        &session_id,
        "prep",
        "The host starts the massaman curry and clears the loungeroom.",
    );
}

/// Add a guest, the late arrival, or record the friend who flaked.
#[spacetimedb::reducer]
pub fn register_attendee(
    ctx: &ReducerContext,
    session_id: String,
    name: String,
    hairstyle: String,
    role: String,
) {
    if ctx
        .db
        .attendee()
        .key()
        .find(format!("{session_id}:{name}"))
        .is_some()
    {
        return;
    }

    ctx.db.attendee().insert(Attendee {
        key: format!("{session_id}:{name}"),
        session_id: session_id.clone(),
        name: name.clone(),
        hairstyle,
        role,
        score: 0,
        last_round: 0,
    });

    log_story(
        ctx,
        &session_id,
        "roster",
        &format!("{name} is on the roster."),
    );
}

#[spacetimedb::reducer]
pub fn set_phase(ctx: &ReducerContext, session_id: String, phase: String) {
    touch(ctx, &session_id, &phase);
    log_story(ctx, &session_id, &phase, "Phase changed.");
}

/// Record one player's result for one gaming round.
#[spacetimedb::reducer]
pub fn record_round(
    ctx: &ReducerContext,
    session_id: String,
    round_no: u32,
    player_name: String,
    score: u32,
    won: bool,
) {
    let key = format!("{session_id}:{round_no}:{player_name}");
    if ctx.db.round_result().key().find(key.clone()).is_some() {
        return;
    }

    ctx.db.round_result().insert(RoundResult {
        key,
        session_id: session_id.clone(),
        round_no,
        player_name: player_name.clone(),
        score,
        won,
        recorded_at: ctx.timestamp,
    });

    if let Some(mut player) = ctx
        .db
        .attendee()
        .key()
        .find(format!("{session_id}:{player_name}"))
    {
        player.score += score;
        player.last_round = round_no;
        ctx.db.attendee().key().update(player);
    }

    let beat = if won { " took the round" } else { " scored" };
    log_story(
        ctx,
        &session_id,
        "gaming",
        &format!("{player_name}{beat} {score} on round {round_no}."),
    );
}

#[spacetimedb::reducer]
pub fn log_event(ctx: &ReducerContext, session_id: String, phase: String, message: String) {
    touch(ctx, &session_id, &phase);
    log_story(ctx, &session_id, &phase, &message);
}

#[spacetimedb::reducer]
pub fn scream_nek_plek(ctx: &ReducerContext, session_id: String) {
    touch(ctx, &session_id, "gaming");
    log_story(
        ctx,
        &session_id,
        "gaming",
        "NEK PLEK! The whole room screams it at the same time.",
    );
}

#[spacetimedb::reducer]
pub fn close_night(ctx: &ReducerContext, session_id: String) {
    touch(ctx, &session_id, "home");
    log_story(
        ctx,
        &session_id,
        "home",
        "Peripherals packed. See you at the next LAN.",
    );
}
