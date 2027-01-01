use crate::state::SharedState;
use rand::RngExt;
use redis::AsyncCommands;
use shared::RareItemDTO;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const CITIES: &[(&str, f64, f64, f64, f64)] = &[
    ("skopje", 41.9985, 21.4380, 0.036, 0.075),
    ("bitola", 41.0290, 21.3350, 0.018, 0.024),
    ("ohrid", 41.1190, 20.8080, 0.018, 0.022),
    ("tetovo", 42.0070, 20.9700, 0.017, 0.025),
    ("kumanovo", 42.1320, 21.7180, 0.018, 0.026),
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
            let &(city, base_lat, base_lon, span_lat, span_lon) =
                &CITIES[rng.random_range(0..CITIES.len())];
            let dlat = rng.random_range(-span_lat..span_lat);
            let dlon = rng.random_range(-span_lon..span_lon);
            (city, base_lat + dlat, base_lon + dlon)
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
