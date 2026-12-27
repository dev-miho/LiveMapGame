use std::str;

use ::serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamScoreDTO {
    pub team_id: String,
    pub score: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoresDeltaDTO {
    pub city_id: String,
    pub team_id: String,
    pub points: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RareItemDTO {
    pub id: String,
    pub city_id: String,
    pub latitude: f64,
    pub longitude: f64,
    pub bonus: i64,
    pub expires_at_ms: u64,
    pub ttl_sec: u64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaimRareRequest {
    pub team_id: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaimRareResponse {
    pub claimed: bool,
    pub bonus_awarded: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CitySummaryDTO {
    pub id: String,
    pub name: String,
    pub center_lat: f64,
    pub center_lon: f64,
    pub default_zoom: i32,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceHealthDTO {
    pub game_core: String,
    pub events_service: String,
    pub error_banner: Option<String>,
    pub active_bots: usize,
    pub active_spectators: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameStateDTO {
    pub health: ServiceHealthDTO,
    pub scores: Vec<TeamScoreDTO>,
    pub rare_items: Vec<RareItemDTO>,
}
