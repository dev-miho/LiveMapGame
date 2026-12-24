CREATE TABLE IF NOT EXISTS cities (
 id VARCHAR(32) PRIMARY KEY,
 name VARCHAR(64) NOT NULL,
 center_lat DOUBLE PRECISION NOT NULL,
 center_lon DOUBLE PRECISION NOT NULL,
 default_zoom INT NOT NULL DEFAULT 13,
 boundary_geojson JSONB
);
CREATE TABLE IF NOT EXISTS teams (
 id VARCHAR(16) PRIMARY KEY,
 name VARCHAR(32) NOT NULL,
 hex_color VARCHAR(16) NOT NULL
);
CREATE TABLE IF NOT EXISTS territories (
 id VARCHAR(64) PRIMARY KEY,
 city_id VARCHAR(32) NOT NULL REFERENCES cities(id) ON DELETE CASCADE,
 name VARCHAR(128) NOT NULL,
 is_generated_fallback BOOLEAN NOT NULL DEFAULT FALSE,
 polygon_geojson JSONB NOT NULL,
 owner_team_id VARCHAR(16) REFERENCES teams(id),
 updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE TABLE IF NOT EXISTS landmarks (
 id VARCHAR(64) PRIMARY KEY,
 city_id VARCHAR(32) NOT NULL REFERENCES cities(id) ON DELETE CASCADE,
 name VARCHAR(128) NOT NULL,
 category VARCHAR(32) NOT NULL,
 lat DOUBLE PRECISION NOT NULL,
 lon DOUBLE PRECISION NOT NULL,
 is_generated_fallback BOOLEAN NOT NULL DEFAULT FALSE
);
INSERT INTO teams (id, name, hex_color) VALUES
 ('red', 'Red Team', '#e63946'),
 ('blue', 'Blue Team', '#2563eb'),
 ('green', 'Green Team', '#16a34a'),
 ('yellow', 'Yellow Team', '#eab308')
ON CONFLICT (id) DO NOTHING;
INSERT INTO cities (id, name, center_lat, center_lon, default_zoom) VALUES
 ('skopje', 'Skopje', 41.9981, 21.4254, 13),
 ('bitola', 'Bitola', 41.0297, 21.3292, 14),
 ('ohrid', 'Ohrid', 41.1231, 20.8016, 14),
 ('tetovo', 'Tetovo', 42.0069, 20.9715, 14),
 ('kumanovo', 'Kumanovo', 42.1322, 21.7144, 14)
ON CONFLICT (id) DO NOTHING;
