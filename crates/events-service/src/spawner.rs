use crate::state::SharedState;
use rand::RngExt;
use redis::AsyncCommands;
use shared::RareItemDTO;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const CITIES: &[(&str, f64, f64)] = &[
    ("skopje", 41.9981, 21.4254),
    ("bitola", 41.0297, 21.3292),
    ("ohrid", 41.1231, 20.8016),
    ("tetovo", 42.0069, 20.9715),
    ("kumanovo", 42.1322, 21.7144),
];
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
pub async fn run_spawner(state: SharedState) {
    let mut interval = tokio::time::interval(Duration::from_secs(25));
    let mut counter: u64 = 1;
    loop {
        interval.tick().await;
        let (city_id, latitude, longitude) = {
            let mut rng = rand::rng();
            let &(city, base_latitude, base_longitude) = &CITIES[rng.random_range(0..CITIES.len())];
            let dlat = rng.random_range(-0.010..0.010);
            let dlon = rng.random_range(-0.012..0.012);
            (city, base_latitude + dlat, base_longitude + dlon)
        };
        let id = format!("r-{counter}");
        counter += 1;
        let ttl_sec: u64 = 90;
        let item = RareItemDTO {
            id: id.clone(),
            city_id: city_id.to_string(),
            latitude,
            longitude,
            bonus: 50,
            expires_at_ms: now_ms() + ttl_sec * 1000,
            ttl_sec,
        };
        let json_str = serde_json::to_string(&item).unwrap();
        let key = format!("rare:item:{id}");
        let mut conn = state.scores.clone();
        let _: () = conn.set_ex(&key, json_str, ttl_sec).await.unwrap();
        let _: () = conn.sadd("rare:active", &id).await.unwrap();
    }
}
