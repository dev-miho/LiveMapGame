use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SimulationMode {
    Weekday,
    Evening,
    Weekend,
}

impl SimulationMode {
    pub fn target_bot_count(self) -> usize {
        match self {
            SimulationMode::Weekday => 3000,
            SimulationMode::Evening => 4200,
            SimulationMode::Weekend => 5000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModeSwitchRequest {
    pub mode: SimulationMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationConfigDTO {
    pub mode: SimulationMode,
    pub target_bots: usize,
    pub rare_items: Vec<RareItemDTO>,
}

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
pub struct CaptureEventDTO {
    pub city_id: String,
    pub territory: String,
    pub new_team: String,
    pub old_team: Option<String>,
    pub timestamp_ms: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScoreBatchDTO {
    pub deltas: Vec<ScoresDeltaDTO>,
    pub captures: Vec<CaptureEventDTO>,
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

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EventsSummaryDTO {
    pub scores: Vec<TeamScoreDTO>,
    pub city_scores: HashMap<String, Vec<TeamScoreDTO>>,
    pub rare_items: Vec<RareItemDTO>,
    pub recent_captures: Vec<CaptureEventDTO>,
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
pub struct TerritoryMapDTO {
    pub id: String,
    pub city_id: String,
    pub name: String,
    pub is_generated_fallback: bool,
    pub polygon_geojson: serde_json::Value,
    pub owner_team_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LandmarkDTO {
    pub id: String,
    pub city_id: String,
    pub name: String,
    pub category: String,
    pub lat: f64,
    pub lon: f64,
    pub is_generated_fallback: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CityMapDataDTO {
    pub city: CitySummaryDTO,
    pub territories: Vec<TerritoryMapDTO>,
    pub landmarks: Vec<LandmarkDTO>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SeedMapBundleDTO {
    pub territories: Vec<TerritoryMapDTO>,
    pub landmarks: Vec<LandmarkDTO>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BotPositionDTO {
    pub bot_id: u32,
    pub team_id: String,
    pub city_id: String,
    pub lat: f64,
    pub lon: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PositionBatchDTO {
    pub total_active_bots: usize,
    pub positions: Vec<BotPositionDTO>,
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
    pub mode: SimulationMode,
    pub health: ServiceHealthDTO,
    pub scores: Vec<TeamScoreDTO>,
    pub city_scores: HashMap<String, Vec<TeamScoreDTO>>,
    pub rare_items: Vec<RareItemDTO>,
    pub territory_owners: HashMap<String, Option<String>>,
    pub recent_captures: Vec<CaptureEventDTO>,
    pub heatmap: HashMap<String, Vec<[f64; 3]>>,
}
