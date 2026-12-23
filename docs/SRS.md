# Software Requirements Specification (SRS)

**Project Title:** Live Map Game  
**Team / Author:** Team 73 - Mihail Bojkovski  
**Version:** 1.0  
**Status:** Draft  
**Date:** 2026-12-23

## Table of Contents
- [1. Introduction](#1-introduction)
  - [1.1 Purpose](#11-purpose)
  - [1.2 Scope](#12-scope)
  - [1.3 Intended Audience](#13-intended-audience)
  - [1.4 Definitions, Acronyms, and Abbreviations](#14-definitions-acronyms-and-abbreviations)
- [2. Personas and Usage Scenarios](#2-personas-and-usage-scenarios)
  - [2.1 User Personas](#21-user-personas)
  - [2.2 Usage Scenarios](#22-usage-scenarios)
- [3. Functional Requirements](#3-functional-requirements)
  - [3.1 Map and Geographic Data](#31-map-and-geographic-data)
  - [3.2 Players, Movement, and Item Collection](#32-players-movement-and-item-collection)
  - [3.3 Territory Control, Leaderboard, and Fault Handling](#33-territory-control-leaderboard-and-fault-handling)
  - [3.4 Simulation and Custom UI Features](#34-simulation-and-custom-ui-features)
- [4. Non-Functional Requirements](#4-non-functional-requirements)
  - [4.1 Performance and Scalability](#41-performance-and-scalability)
  - [4.2 Architecture, Isolation, and Reliability](#42-architecture-isolation-and-reliability)
  - [4.3 Security and Cloud Hosting](#43-security-and-cloud-hosting)

---

## 1. Introduction

### 1.1 Purpose
This document defines the software requirements for **Live Map Game**, a real-time web game built with a microservices architecture (`game-core`, `events-service`, and `simulator`). In the game, players move around the city in teams, collect items near landmarks, and compete for control over city territories while spectators watch the map update live in the browser.

The maps use real OpenStreetMap data (roads, parks, monuments, and landmarks) for five cities in Macedonia: **Skopje, Bitola, Ohrid, Tetovo, and Kumanovo**. Where OpenStreetMap records are incomplete or sparse, the system fills the gaps with generated fallback data.

### 1.2 Scope
**In Scope:**
- Interactive live maps for Skopje, Bitola, Ohrid, Tetovo, and Kumanovo using OpenStreetMap streets, parks, monuments, and landmarks, with generated fallback zones and landmarks where real records are missing.
- Core game mechanics for team movement, automatic item pickup within 50 meters of a landmark, territory ownership by team majority, and live global and per-city team leaderboards.
- Software simulator running 3,000 to 5,000 bot players (with higher active counts during evenings and weekends), random time-limited rare item events, and 5,000 to 10,000 concurrent simulated spectators.
- Containerized microservices deployment with separate databases per service (`PostgreSQL` for `game-core`, `Redis` for `events-service`), graceful degradation when `events-service` goes down, and public cloud deployment on Azure.
- Custom UI additions: a switch for daytime/evening/weekend simulation load, an activity heatmap with a live list of recent territory captures, and a status bar showing microservice health and active bot/spectator counts.

**Out of Scope:**
- Physical GPS hardware or mobile apps. All player movement is generated in software by bots, and users open the application only in a web browser.
- User registration, login/authentication, chat, or in-game payments.

### 1.3 Intended Audience

| Audience | How They Use This Document |
| --- | --- |
| Course Instructors & TAs | To verify that all project rules are covered (separate microservices, separate databases, live map updates, and bot/spectator load targets) during grading and defense. |
| Development Team (Team 73) | Used as the baseline reference when writing the Software Design Document (`docs/SDD.md`), defining API endpoints and database schemas, and testing the system. |

### 1.4 Definitions, Acronyms, and Abbreviations

| Term / Acronym | Description |
| --- | --- |
| Territory | A zone or neighbourhood on a city map that teams compete to capture and hold. |
| Landmark | A real monument, park, or notable place (or a generated point if OSM data is missing) where items appear. |
| Rare Item | A bonus item that spawns at a random city coordinate for a limited time and attracts nearby bots. |
| OSM | OpenStreetMap, the open geographic database used for city roads, parks, and landmarks. |
| GeoJSON | Standard JSON format used to represent map points, road segments, and territory polygons. |
| SSE | Server-Sent Events, used to push live map and score updates from the server to the browser over HTTP. |


---

## 2. Personas and Usage Scenarios

### 2.1 User Personas

**Persona 1: Marko (21, FINKI student from Skopje - Live Spectator)**
- **Context:** Opens the web app on breaks between lectures to follow how his favorite team is doing in Skopje.
- **Goals:** Check which team holds Karposh and Centar, spot newly spawned rare items on the map, and check the live leaderboard without refreshing the tab.
- **Frustrations:** Slow map loading or outdated scores that require manual page reloads.

**Persona 2: Elena (28, Teaching Assistant - Simulation Operator)**
- **Context:** Evaluates and tests the system during the project defense.
- **Goals:** Switch between daytime, evening, and weekend traffic modes, verify that 3,000-5,000 bots and 5,000-10,000 spectators are running, and stop `events-service` to check that the main app stays up and shows a clear error message instead of crashing.
- **Frustrations:** No clear warning when a microservice goes down, or no visibility into current bot and spectator numbers.


### 2.2 Usage Scenarios

1. **Scenario 1 - Switching cities and fallback map data:**  
   Marko opens the map on Skopje and then switches to Tetovo and Kumanovo. Each city loads its street network, landmarks, and territory borders by combining imported OpenStreetMap data with generated Voronoi zones and fallback landmarks where OSM tags are incomplete.

2. **Scenario 2 - Rare item spawn and `< 50 m` collection:**  
   `events-service` spawns a rare item in Ohrid with a 90-second countdown timer. Bots near that area change direction along the road network and move toward the item. The first bot to get closer than 50 meters collects it and earns bonus points for its team before the timer runs out.

3. **Scenario 3 - Evening and weekend peak traffic:**  
   Elena uses the UI control bar to switch the simulator from weekday daytime mode to weekend mode. Active bots scale up toward 5,000 while 5,000 to 10,000 simulated spectators remain connected to the live stream without freezing the browser UI.

4. **Scenario 4 - Microservice failure (Graceful Degradation):**  
   While the simulation is running, Elena stops the `events-service` container (`docker compose stop events-service`). Within a few seconds, a warning banner appears at the top of the page explaining that rare items and leaderboard updates are temporarily offline, while bot movement and territory colors on the map continue updating normally.

---

## 3. Functional Requirements

### 3.1 Map and Geographic Data
- **FR-01:** The application shall provide interactive maps for five cities in Macedonia: Skopje, Bitola, Ohrid, Tetovo, and Kumanovo.
- **FR-02:** Each city shall be split into territories (neighbourhoods or zones) with clear polygon boundaries.
- **FR-03:** The system shall import real OpenStreetMap data for streets, parks, monuments, and landmarks for all five cities, keeping visible `© OpenStreetMap contributors` attribution on the map.
- **FR-04:** Where OpenStreetMap data is missing territory borders or has too few landmarks, the system shall generate fallback polygons and landmarks so every city is playable.

### 3.2 Players, Movement, and Item Collection
- **FR-05:** Each bot player shall belong to a color-coded team and move along the city street network, sending periodic batched coordinate updates to the backend.
- **FR-06:** On every update batch, the system shall determine which territory each player is currently standing in.
- **FR-07:** When a player moves within 50 meters of a landmark with an available item, the item shall be collected automatically and that landmark shall enter a short cooldown.
- **FR-08:** `events-service` shall periodically spawn rare items at random valid city coordinates for a limited time (TTL).
- **FR-09:** Nearby bots in the same city shall redirect their movement toward active rare items; if collected within 50 meters before the timer expires, the player's team receives bonus points, otherwise the item expires and disappears.

### 3.3 Territory Control, Leaderboard, and Fault Handling
- **FR-10:** Each territory shall be owned by the team that currently has the highest number of players inside it. Territories start neutral; on a tie or when empty, a territory keeps its previous owner (or stays neutral if never captured).
- **FR-11:** Whenever territory ownership changes, the system shall update the map state and log a territory capture event.
- **FR-12:** Team scores shall be calculated from landmark pickups, rare item bonuses, and controlled territories, and displayed on a live leaderboard (overall and per city).
- **FR-13:** Connected browsers shall receive live updates for territory colors, rare items, and scores over SSE without manual page reloads.
- **FR-14:** If `events-service` goes down or becomes unreachable, `game-core` shall continue updating the live map and territory ownership while showing an error banner in the UI stating that rare events and rankings are temporarily unavailable.

### 3.4 Simulation and Custom UI Features
- **FR-15:** The simulator shall run 3,000 to 5,000 bot players in teams along city streets, sending position batches every 2 to 5 seconds, with higher active bot counts during evenings and weekends.
- **FR-16:** The simulator shall maintain 5,000 to 10,000 concurrent simulated spectators subscribed to live updates.
- **FR-17:** The UI shall include a control switch to change the simulation mode between weekday daytime, evening, and weekend profiles at runtime.
- **FR-18:** The UI shall include a toggleable player activity heatmap overlay and a live feed of recent territory captures.
- **FR-19:** The UI shall display a status bar showing the health (`UP` / `DOWN`) of each service together with current active bot and spectator counts.

---

## 4. Non-Functional Requirements

### 4.1 Performance and Scalability
- **NFR-01 (Live Latency):** Territory ownership flips, rare item spawns, and leaderboard changes shall reach connected browsers within 2 seconds.
- **NFR-02 (Bot Throughput):** The backend shall process batched position updates from 3,000 to 5,000 bots every 2 to 5 seconds without dropping batches or letting unprocessed requests pile up.
- **NFR-03 (Spectator Load):** The streaming endpoint shall support 5,000 to 10,000 concurrent simulated spectators receiving state snapshots without running out of memory or slowing down the UI.
- **NFR-04 (Spatial Check Speed):** All `< 50 m` proximity checks and point-in-territory checks for one batch cycle shall finish in under 1 second.

### 4.2 Architecture, Isolation, and Reliability
- **NFR-05 (Microservices & Database Isolation):** `game-core` (PostgreSQL) and `events-service` (Redis) shall run as separate services with separate databases. Cross-service data access is allowed only over HTTP REST APIs using shared JSON DTO contracts.
- **NFR-06 (Docker Compose Startup):** Every service, database, and simulator shall run in its own Docker container, and the entire stack shall start with a single `docker compose up` command.
- **NFR-07 (Graceful Degradation):** Internal HTTP calls from `game-core` to `events-service` shall use short timeouts and a circuit breaker so that if `events-service` stops, `game-core` stays responsive and displays the UI warning banner within 3 seconds.

### 4.3 Security and Cloud Hosting
- **NFR-08 (HTTPS & Network Isolation):** The public deployment shall be served over HTTPS behind a reverse proxy, while PostgreSQL and Redis ports stay private inside the internal Docker network.
- **NFR-09 (Input Validation):** REST endpoints shall validate JSON fields and geographic coordinate bounds, returning HTTP `4xx` errors on invalid requests.
- **NFR-10 (Cloud Availability):** The system shall be deployed on a Linux VM on Microsoft Azure (within the 100 USD student credit) and stay online continuously without auto-sleeping until March 1, 2027.
