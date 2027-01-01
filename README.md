# Live Map Game

Real-time location-based territory control web game covering five cities in Macedonia (**Skopje, Bitola, Ohrid, Tetovo, and Kumanovo**), built with **Rust** (`Axum`, `Tokio`, `Leptos WASM`, `PostgreSQL`, and `Redis`) for the *Software Design and Architecture* course (Team 73 - Mihail Bojkovski).

## Documentation
- Software Requirements Specification: [`docs/SRS.md`](docs/SRS.md)
- Software Design Document: [`docs/SDD.md`](docs/SDD.md)

## Architecture & Workspace Crates
- `crates/shared` - Shared Serde DTO models used across backend services, simulator, and the WASM frontend.
- `crates/game-core` - Main Axum service owning PostgreSQL (`core-db`), in-memory `rstar` R-Tree spatial index (`< 50 m` pickup and territory majority calculation), SSE broadcaster (`/api/stream`), and circuit breaker.
- `crates/events-service` - Independent Axum microservice owning Redis (`events-redis`) for TTL rare item spawns, sorted-set global and per-city leaderboards, and recent territory capture history.
- `crates/simulator` - Simulates 3,000-5,000 bot players moving along real OpenStreetMap street networks (`Weekday`, `Evening`, and `Weekend` profiles) and 5,000-10,000 concurrent SSE spectators.
- `crates/frontend` - Modular Leptos 0.7 (Rust -> WebAssembly via Trunk) UI styled with Tailwind CSS and rendered over Leaflet + `Leaflet.heat` (bounded to Macedonia).
- `crates/osm-import` - CLI importer for fetching OpenStreetMap streets, landmarks, parks, and neighbourhoods from Overpass API, generating Voronoi fallback territories, and exporting `data/cities/seed_map_data.json`.

## Running with Docker Compose
The entire system (databases, migrations, offline OpenStreetMap city seed data, backend microservices, simulator, and Caddy reverse proxy) starts with a single command:

```bash
docker compose up --build
```

Open in a browser:
- **http://localhost:8080**

### Testing Graceful Degradation
While the system is running, stop `events-service`:

```bash
docker compose stop events-service
```

Within ~3 seconds, the circuit breaker in `game-core` opens, `events: DOWN` and the warning banner appear in the UI, while bot movement, heatmap updates, and territory ownership colors keep updating normally. Restart it with:

```bash
docker compose start events-service
```

## Local Development
Start only PostgreSQL (`127.0.0.1:5432`) and Redis (`127.0.0.1:6379`):

```bash
docker compose -f docker-compose.dev.yml up -d
```

Build the Leptos WASM frontend and run the services locally:

```bash
cd crates/frontend && trunk build && cd ../..

cargo run -p events-service
cargo run -p game-core
cargo run -p simulator
```

Open **http://127.0.0.1:3000**.

## Unit Tests
```bash
cargo test -p game-core
```
