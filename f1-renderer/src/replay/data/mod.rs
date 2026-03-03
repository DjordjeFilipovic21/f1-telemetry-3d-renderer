pub mod common;
pub mod qualifying;
pub mod race;

use anyhow::{Context, Result};
use serde::Deserialize;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use crate::replay::args::SessionType;

pub use common::TrackLayout;
pub use qualifying::{DrsZone, QualifyingFrame, QualifyingReplayData, QualifyingSegment};
pub use race::RaceReplayData;

#[derive(Debug, Clone)]
pub enum ReplayInput {
    Race(RaceReplayData),
    Qualifying(QualifyingReplayData),
}

#[derive(Deserialize)]
struct ReplayEnvelope {
    session_type: Option<String>,
    race: Option<RaceReplayData>,
    qualifying: Option<QualifyingReplayData>,
}

pub fn load_replay_input(path: &Path, preferred: Option<SessionType>) -> Result<ReplayInput> {
    let file = File::open(path)
        .with_context(|| format!("Failed to open replay data: {}", path.display()))?;
    let reader = BufReader::new(file);
    let value: serde_json::Value =
        serde_json::from_reader(reader).context("Failed to parse input JSON")?;

    if let Some(mode) = preferred {
        return match mode {
            SessionType::Race => try_parse_race(&value)
                .map(ReplayInput::Race)
                .context("Failed to parse race payload"),
            SessionType::Qualifying => try_parse_qualifying(&value)
                .map(ReplayInput::Qualifying)
                .context("Failed to parse qualifying payload"),
        };
    }

    if let Ok(race) = try_parse_race(&value) {
        return Ok(ReplayInput::Race(race));
    }
    if let Ok(quali) = try_parse_qualifying(&value) {
        return Ok(ReplayInput::Qualifying(quali));
    }

    Err(anyhow::anyhow!(
        "Could not infer replay payload type. Use --session-type race|qualifying."
    ))
}

fn try_parse_race(value: &serde_json::Value) -> Result<RaceReplayData> {
    if let Ok(env) = serde_json::from_value::<ReplayEnvelope>(value.clone()) {
        if matches!(env.session_type.as_deref(), Some("race")) {
            if let Some(r) = env.race {
                return Ok(r);
            }
        }
        if let Some(r) = env.race {
            return Ok(r);
        }
    }
    serde_json::from_value::<RaceReplayData>(value.clone())
        .context("legacy race format parse failed")
}

fn try_parse_qualifying(value: &serde_json::Value) -> Result<QualifyingReplayData> {
    if let Ok(env) = serde_json::from_value::<ReplayEnvelope>(value.clone()) {
        if matches!(env.session_type.as_deref(), Some("qualifying")) {
            if let Some(q) = env.qualifying {
                return Ok(q);
            }
        }
        if let Some(q) = env.qualifying {
            return Ok(q);
        }
    }
    serde_json::from_value::<QualifyingReplayData>(value.clone())
        .context("legacy qualifying format parse failed")
}
