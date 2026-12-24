use::serde::{ Serialize,Deserialize};

#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct TeamScoreDTO{
    pub team_id: String,
    pub score: i64,
}

#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct ScoresDeltaDTO{
    pub city_id: String,
    pub team_id: String,
    pub points: i64,
}