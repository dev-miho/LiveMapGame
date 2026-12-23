# Software Design Document (SDD)

**Project Title:** Live Map Game  
**Team / Author:** Team 73 - Mihail Bojkovski  
**Version:** 1.0  
**Status:** Draft  
**Date:** 2026-12-22

## Table of Contents
- [1. Introduction and Design Goals](#1-introduction-and-design-goals)
  - [1.1 Purpose](#11-purpose)
  - [1.2 Main Design Goals](#12-main-design-goals)
- [2. System Architecture (C4 Model)](#2-system-architecture-c4-model)
  - [2.1 Tech Stack](#21-tech-stack)
  - [2.2 C4 Level 1 - System Context](#22-c4-level-1---system-context)
  - [2.3 C4 Level 2 - Container Diagram](#23-c4-level-2---container-diagram)
  - [2.4 C4 Level 3 - Internal Components](#24-c4-level-3---internal-components)
- [3. Data and Database Design](#3-data-and-database-design)
  - [3.1 PostgreSQL Schema (game-core)](#31-postgresql-schema-game-core)
  - [3.2 Redis Data Layout (events-service)](#32-redis-data-layout-events-service)
  - [3.3 In-Memory State and Spatial Checks](#33-in-memory-state-and-spatial-checks)
  - [3.4 Importing OSM Data and Generating Fallbacks](#34-importing-osm-data-and-generating-fallbacks)
- [4. API and UI Design](#4-api-and-ui-design)
  - [4.1 Public Endpoints](#41-public-endpoints)
  - [4.2 Internal Endpoints](#42-internal-endpoints)
  - [4.3 Shared Cargo Workspace and JSON Models](#43-shared-cargo-workspace-and-json-models)
  - [4.4 Frontend Layout](#44-frontend-layout)
- [5. Runtime Flows (Sequence Diagrams)](#5-runtime-flows-sequence-diagrams)
  - [5.1 Bot Position Batch and Territory Capture](#51-bot-position-batch-and-territory-capture)
  - [5.2 Rare Item Spawn and Collection](#52-rare-item-spawn-and-collection)
  - [5.3 Graceful Degradation When events-service Stops](#53-graceful-degradation-when-events-service-stops)
- [6. Deployment and Infrastructure](#6-deployment-and-infrastructure)
  - [6.1 Docker Compose Setup](#61-docker-compose-setup)
  - [6.2 Azure VM Hosting](#62-azure-vm-hosting)
- [7. Architectural Decision Records (ADRs)](#7-architectural-decision-records-adrs)
  - [7.1 ADR-01: Using Rust (Axum + Tokio) for Backend and Simulator](#71-adr-01-using-rust-axum--tokio-for-backend-and-simulator)
  - [7.2 ADR-02: Server-Sent Events (SSE) Instead of WebSockets](#72-adr-02-server-sent-events-sse-instead-of-websockets)
  - [7.3 ADR-03: Keeping Live Bot Positions in Memory Instead of PostgreSQL](#73-adr-03-keeping-live-bot-positions-in-memory-instead-of-postgresql)
  - [7.4 ADR-04: Splitting Data Between PostgreSQL and Redis](#74-adr-04-splitting-data-between-postgresql-and-redis)

---

## 1. Introduction and Design Goals

### 1.1 Purpose
This document describes the technical design of **Live Map Game** based on the requirements in `docs/SRS.md`. It explains how the backend is split into microservices, how each service stores its own data, how the bot and spectator simulation works under load, and how the whole project is packaged with Docker Compose and deployed on Azure.

### 1.2 Main Design Goals
When designing the system, four practical limits from the project topic had the biggest impact:
1. `game-core` and `events-service` have to be completely separate services with separate databases. Neither service is allowed to connect to the other service's database, so all communication between them goes over internal HTTP endpoints.
2. If `events-service` stops working, `game-core` cannot crash or freeze waiting on network timeouts. The live map and territory control must keep working and show a clear warning banner in the browser within 3 seconds.
3. The whole stack (two backend services, PostgreSQL, Redis, reverse proxy, 3,000-5,000 moving bots, and 5,000-10,000 simulated spectators) has to run smoothly on one small Azure student VM without running out of RAM or credits before March 1, 2027.
4. Everything must start cleanly with a single `docker compose up` command, without manual SQL scripts or live dependency on the external Overpass API during gameplay.

---

## 2. System Architecture (C4 Model)

### 2.1 Tech Stack

| Part of System | Technology | Why It Is Used |
| --- | --- | --- |
| Backend Services (`game-core`, `events-service`) | Rust, Axum, Tokio, Serde | Uses very little RAM and handles thousands of async HTTP/SSE connections easily on a 2-vCPU VM. |
| Geometry & Distance Checks | Rust crates `geo`, `rstar` | In-memory R-tree index for `< 50 m` pickup checks, point-in-polygon territory checks, and Voronoi fallback zones. |
| Core Database (`core-db`) | PostgreSQL 16 (`sqlx`) | Stores cities, GeoJSON territory polygons, landmarks, teams, and saved territory owners. |
| Events Storage (`events-redis`) | Redis 7 (with AOF enabled) | Built-in key expiration (`TTL`) for rare items, sorted sets (`ZSET`) for leaderboards, and lists for recent captures. |
| Load Generator (`simulator`) | Rust, Tokio, `reqwest` | Runs 3,000-5,000 bot tasks moving along street graphs and 5,000-10,000 open SSE streams in one lightweight binary. |
| Frontend & Reverse Proxy (`web-proxy`) | Rust Leptos (WASM via Trunk), Tailwind CSS, Leaflet, `Leaflet.heat`, Caddy | Full-stack Rust UI sharing DTOs with backend, styled with Tailwind, rendered over Leaflet and served behind Caddy. |

### 2.2 C4 Level 1 - System Context
Human users (spectators watching the map, or an operator testing traffic modes and service health) open the web app in a browser over HTTPS. Map data for Skopje, Bitola, Ohrid, Tetovo, and Kumanovo is pulled from OpenStreetMap (Overpass API) during data preparation and saved as local GeoJSON files inside the repository so the running game never breaks if Overpass is slow or offline.

```mermaid
flowchart TB
    user["Browser User (Spectator / Operator)"]
    system["Live Map Game System"]
    osm["OpenStreetMap / Overpass API"]

    user -->|"Views live map, switches modes (HTTPS / SSE)"| system
    system -->|"Imports city roads, parks, and landmarks (GeoJSON)"| osm
```

### 2.3 C4 Level 2 - Container Diagram
Each box inside the Docker network below runs in its own container. Only `web-proxy` exposes ports `80` and `443` to the outside world; PostgreSQL, Redis, and the Rust services stay on the internal Docker network.

```mermaid
flowchart TB
    browser["Web Browser"]

    subgraph docker["Docker Compose Network"]
        proxy["web-proxy (Caddy + Leptos WASM UI)"]
        core["game-core (Rust / Axum)"]
        pg[("core-db (PostgreSQL 16)")]
        events["events-service (Rust / Axum)"]
        redis[("events-redis (Redis 7)")]
        sim["simulator (Rust / Tokio)"]
    end

    browser -->|"HTTPS (UI, REST, SSE)"| proxy
    proxy -->|"HTTP /api/*"| core

    core -->|"SQL (sqlx)"| pg
    core -->|"HTTP REST (timeout + circuit breaker)"| events
    events -->|"Redis TCP"| redis

    sim -->|"Batched POST positions (3k-5k bots)"| core
    sim -->|"5k-10k SSE connections"| core
    sim -->|"GET active mode & rare items"| core
```

### 2.4 C4 Level 3 - Internal Components

#### Inside `game-core`
`game-core` handles map data, player movement checks, territory ownership, and live SSE streaming to browsers.

```mermaid
flowchart LR
    router["Axum HTTP & SSE Router"]
    batch["Batch Position Handler"]
    spatial["Spatial Index (rstar + geo)"]
    world["In-Memory World State"]
    stream["SSE Snapshot Broadcaster"]
    ev_client["Events HTTP Client (Circuit Breaker)"]
    db_repo["Postgres Repository (sqlx)"]

    router --> batch
    router --> stream
    batch --> spatial
    spatial --> world
    batch --> ev_client
    world --> stream
    world --> db_repo
```

- `Axum HTTP & SSE Router`: Exposes the public `/api/*` routes and `/api/stream`. Uses an `AtomicUsize` counter that increments when an SSE client connects and decrements on drop so the UI always has the exact live spectator count.
- `Batch Position Handler` & `Spatial Index`: Takes batches of bot coordinates, runs R-tree queries to check if a bot is within 50 meters of a landmark or active rare item, and checks which territory polygon contains each bot.
- `In-Memory World State`: Stores current bot positions, per-landmark cooldown timestamps, player counts per team in each territory, current territory owners, and grid cells for the activity heatmap.
- `SSE Snapshot Broadcaster`: Every second, builds one JSON snapshot wrapped in `Arc<String>` and sends it through a `tokio::sync::broadcast` channel to all connected spectators.
- `Events HTTP Client (Circuit Breaker)`: Talks to `events-service` to report points, territory captures, and rare-item pickups, and polls current scores/rare items. If `events-service` fails 3 times in a row (or hits an 800 ms timeout), the circuit breaker opens so `game-core` stops waiting on it.
- `Postgres Repository`: Runs SQL migrations on startup, loads the 5 cities into memory, and saves territory owner changes to `core-db`.

#### Inside `events-service`
`events-service` manages temporary rare items, team score calculations, leaderboards, and the capture log.

```mermaid
flowchart LR
    e_router["Axum REST Router"]
    spawner["Rare Item Spawner (Tokio Timer)"]
    scores["Score & Leaderboard Service"]
    feed["Capture Feed Service"]
    r_conn["Redis Connection Pool"]

    e_router --> scores
    e_router --> feed
    spawner --> r_conn
    scores --> r_conn
    feed --> r_conn
```

- `Rare Item Spawner`: Runs on a background timer (every 20-40 seconds), picks a random valid city coordinate, and creates a rare item in Redis with a TTL between 60 and 120 seconds.
- `Score & Leaderboard Service`: Updates global and per-city team totals in Redis sorted sets whenever `game-core` reports landmark pickups, territory control ticks, or a claimed rare item.
- `Capture Feed Service`: Pushes recent territory ownership changes into a capped Redis list (latest 50 items).

#### Inside `simulator`
- `Street Graph Builder`: Loads each city's `roads.geojson` into an in-memory graph (`petgraph`) so bots walk along actual streets instead of flying in straight lines across buildings.
- `Bot Manager`: Runs 3,000 to 5,000 bots split across 4 teams (`red`, `blue`, `green`, `yellow`) and across all 5 cities. Adjusts how many bots are active based on the selected mode (`weekday`: ~3,000, `evening`: ~4,200, `weekend`: ~5,000). If an active rare item is within 800 meters in the same city, bots pick street edges leading toward that item.
- `Batch Sender`: Groups bot positions into chunks of ~1,000 coordinates and sends them via `POST` every 2.5 seconds.
- `Spectator Tasks`: Spawns 5,000 to 10,000 async tasks that open `/api/stream` and read SSE messages continuously.

---

## 3. Data and Database Design

### 3.1 PostgreSQL Schema (`game-core`)
`core-db` stores static city data, territory borders, landmarks, teams, and the last known owner of each territory. Migrations run automatically on startup through `sqlx::migrate!()`.

```mermaid
erDiagram
    cities ||--o{ territories : has
    cities ||--o{ landmarks : has
    teams ||--o{ territories : owns

    cities {
        varchar id PK
        varchar name
        double center_lat
        double center_lon
        int default_zoom
        jsonb boundary_geojson
    }

    teams {
        varchar id PK
        varchar name
        varchar hex_color
    }

    territories {
        varchar id PK
        varchar city_id FK
        varchar name
        boolean is_generated_fallback
        jsonb polygon_geojson
        varchar owner_team_id FK
        timestamptz updated_at
    }

    landmarks {
        varchar id PK
        varchar city_id FK
        varchar name
        varchar category
        double lat
        double lon
        boolean is_generated_fallback
    }
```

Storing GeoJSON polygons in `JSONB` lets us use the standard `postgres:16-alpine` image without extra extensions, since `game-core` loads the polygons into Rust `geo::Polygon` structs and indexes them in RAM on startup.

### 3.2 Redis Data Layout (`events-service`)
`events-redis` belongs exclusively to `events-service` and uses these keys:

| Key Pattern | Redis Type | TTL | What It Stores |
| --- | --- | --- | --- |
| `rare:item:{id}` | String (JSON) | 60-120 s | `{ id, city_id, lat, lon, bonus_points, expires_at_ms }`. Redis deletes it automatically on timeout. |
| `rare:active` | Set | None | IDs of currently active rare items (stale IDs are removed if `rare:item:{id}` no longer exists). |
| `scores:global` | Sorted Set (`ZSET`) | None | Total score per `team_id` across all cities. |
| `scores:city:{city_id}` | Sorted Set (`ZSET`) | None | Score per `team_id` for a single city. |
| `captures:recent` | List (`LPUSH` + `LTRIM 0 49`) | None | Last 50 territory capture events as JSON strings. |
| `spawns:{city_id}` | List | None | Valid street/park points sent once by `game-core` at startup so `events-service` can pick random spawn coordinates without reading `core-db`. |

### 3.3 In-Memory State and Spatial Checks
Running 5,000 SQL `UPDATE` statements every 2.5 seconds just for bot coordinates would put pointless write load on PostgreSQL, because those coordinates become outdated two seconds later. Instead, `game-core` processes movement in memory:
1. **Landmark `< 50 m` pickup:** All landmarks are placed in an `rstar::RTree` at startup. For each bot position, the R-tree returns nearby landmarks, and Haversine distance checks if the bot is closer than `50.0` meters. Collected landmarks store a timestamp in a map with a 15-second cooldown so one bot standing near a monument cannot farm points every tick.
2. **Territory lookup and majority rule:** Territory bounding boxes are also indexed in an R-tree, and `geo::Contains` checks the exact polygon. After counting all bots per team inside a territory:
  - If one team strictly has the highest player count (`top > second` and `top > 0`), that team takes control of the territory.
  - If there is a tie for first place or zero bots inside, the territory keeps its previous owner (or stays neutral if nobody has captured it yet).
3. **Heatmap grid:** Instead of sending 5,000 individual bot coordinates to every browser every second, `game-core` rounds bot positions into ~100 m grid cells (`[lat, lon, count]`) per city. That keeps the SSE JSON payload small while giving `Leaflet.heat` everything it needs.

### 3.4 Importing OSM Data and Generating Fallbacks
A preparation tool (`tools/osm-import`) fetches OpenStreetMap data for Skopje, Bitola, Ohrid, Tetovo, and Kumanovo and writes clean `roads.geojson`, `landmarks.geojson`, and `territories.geojson` files into `data/cities/<city>/`:
- **Roads:** Extracts main walkable/drivable `highway` ways and keeps only the largest connected graph component so bots never spawn on disconnected road fragments.
- **Landmarks:** Extracts monuments, memorials, parks, and tourist attractions. If a city or zone has too few OSM landmarks (under 15), extra generated points are placed at major street intersections with `is_generated_fallback = true`.
- **Territories:** In Skopje, existing OSM municipality/neighbourhood polygons are used where available. In smaller cities (Bitola, Ohrid, Tetovo, Kumanovo), OSM mostly has neighbourhood center points (`place=neighbourhood` / `suburb`) rather than full borders, so Voronoi polygons
