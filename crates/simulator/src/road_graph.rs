use std::{collections::HashMap, fs, path::Path};

pub struct CityRoadGraph {
    pub city_id: &'static str,
    pub nodes: Vec<(f64, f64)>,
    pub adj: Vec<Vec<usize>>,
}

impl CityRoadGraph {
    pub fn load(data_dir: &str, city_id: &'static str, fallback_center: (f64, f64)) -> Self {
        let path = Path::new(data_dir).join(format!("{city_id}_roads.json"));
        let polylines: Vec<Vec<[f64; 2]>> = fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default();

        let mut nodes: Vec<(f64, f64)> = Vec::new();
        let mut adj: Vec<Vec<usize>> = Vec::new();
        let mut grid_to_node: HashMap<(i64, i64), usize> = HashMap::new();

        let mut get_or_insert = |lat: f64, lon: f64,
                                 nodes: &mut Vec<(f64, f64)>,
                                 adj: &mut Vec<Vec<usize>>|
         -> usize {
            let key = ((lat * 20_000.0).round() as i64, (lon * 20_000.0).round() as i64);
            if let Some(&idx) = grid_to_node.get(&key) {
                idx
            } else {
                let idx = nodes.len();
                nodes.push((lat, lon));
                adj.push(Vec::new());
                grid_to_node.insert(key, idx);
                idx
            }
        };

        for line in polylines {
            for pair in line.windows(2) {
                let u = get_or_insert(pair[0][0], pair[0][1], &mut nodes, &mut adj);
                let v = get_or_insert(pair[1][0], pair[1][1], &mut nodes, &mut adj);
                if u != v {
                    if !adj[u].contains(&v) {
                        adj[u].push(v);
                    }
                    if !adj[v].contains(&u) {
                        adj[v].push(u);
                    }
                }
            }
        }

        if nodes.len() < 4 {
            nodes.clear();
            adj.clear();
            let (clat, clon) = fallback_center;
            for r in -3..=3 {
                for c in -3..=3 {
                    nodes.push((clat + r as f64 * 0.003, clon + c as f64 * 0.003));
                    adj.push(Vec::new());
                }
            }
            let side = 7usize;
            for r in 0..side {
                for c in 0..side {
                    let u = r * side + c;
                    if r + 1 < side {
                        let v = (r + 1) * side + c;
                        adj[u].push(v);
                        adj[v].push(u);
                    }
                    if c + 1 < side {
                        let v = r * side + (c + 1);
                        adj[u].push(v);
                        adj[v].push(u);
                    }
                }
            }
        }

        println!("Loaded road graph for {}: {} nodes", city_id, nodes.len());

        Self {
            city_id,
            nodes,
            adj,
        }
    }

    pub fn segment_length_meters(&self, u: usize, v: usize) -> f64 {
        let (lat1, lon1) = self.nodes[u];
        let (lat2, lon2) = self.nodes[v];
        let dlat = (lat2 - lat1) * 111_320.0;
        let dlon = (lon2 - lon1) * 111_320.0 * lat1.to_radians().cos();
        (dlat * dlat + dlon * dlon).sqrt().max(5.0)
    }
}
