mod bindings;

use bindings::*;
use js_sys::{Array, JSON, Object, Reflect};
use shared::{CityMapDataDTO, RareItemDTO};
use std::{cell::RefCell, collections::HashMap};
use wasm_bindgen::{JsCast, closure::Closure, prelude::*};

pub const MK_MIN_LAT: f64 = 40.80;
pub const MK_MIN_LON: f64 = 20.40;
pub const MK_MAX_LAT: f64 = 42.40;
pub const MK_MAX_LON: f64 = 23.08;
pub const MK_MIN_ZOOM: i32 = 8;

struct MapHandles {
    map: LeafletMap,
    city_layer: LayerGroup,
    rare_layer: LayerGroup,
    heat_layer: HeatLayer,
    territories: HashMap<String, GeoJsonLayer>,
}

thread_local! {
    static MAP_STATE: RefCell<Option<MapHandles>> = const { RefCell::new(None) };
}

fn set_prop(obj: &Object, key: &str, val: impl Into<JsValue>) {
    let _ = Reflect::set(obj, &JsValue::from_str(key), &val.into());
}

fn lat_lon(lat: f64, lon: f64) -> Array {
    Array::of2(&JsValue::from_f64(lat), &JsValue::from_f64(lon))
}

fn team_hex(team_id: Option<&str>) -> &'static str {
    match team_id {
        Some("red") => "#e63946",
        Some("blue") => "#2563eb",
        Some("green") => "#16a34a",
        Some("yellow") => "#eab308",
        _ => "#64748b",
    }
}

pub fn init_macedonia_map() {
    let Some(win) = web_sys::window() else { return };

    let cb = Closure::once_into_js(move || {
        MAP_STATE.with(|cell| {
            if cell.borrow().is_some() {
                return;
            }
            let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
                return;
            };
            if doc.get_element_by_id("map").is_none() {
                return;
            }

            let bounds = l_lat_lng_bounds(
                &lat_lon(MK_MIN_LAT, MK_MIN_LON),
                &lat_lon(MK_MAX_LAT, MK_MAX_LON),
            );

            let map_opts = Object::new();
            set_prop(&map_opts, "maxBounds", bounds);
            set_prop(&map_opts, "maxBoundsViscosity", 1.0_f64);
            set_prop(&map_opts, "minZoom", MK_MIN_ZOOM);

            let map = l_map("map", &map_opts).set_view(&lat_lon(41.9981, 21.4254), 13);

            let tile_opts = Object::new();
            set_prop(&tile_opts, "maxZoom", 19_i32);
            set_prop(
                &tile_opts,
                "attribution",
                "&copy; OpenStreetMap contributors",
            );
            l_tile_layer(
                "https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png",
                &tile_opts,
            )
            .add_tile_to(&map);

            let city_layer = l_layer_group().add_group_to(&map);
            let rare_layer = l_layer_group().add_group_to(&map);

            let heat_opts = Object::new();
            set_prop(&heat_opts, "radius", 22_i32);
            set_prop(&heat_opts, "blur", 16_i32);
            set_prop(&heat_opts, "maxZoom", 15_i32);
            let heat_layer = l_heat_layer(&Array::new(), &heat_opts).add_heat_to(&map);

            *cell.borrow_mut() = Some(MapHandles {
                map,
                city_layer,
                rare_layer,
                heat_layer,
                territories: HashMap::new(),
            });
        });
    });

    let _ = win.request_animation_frame(cb.unchecked_ref());
}

pub fn fly_to(lat: f64, lon: f64, zoom: i32) {
    let clat = lat.clamp(MK_MIN_LAT, MK_MAX_LAT);
    let clon = lon.clamp(MK_MIN_LON, MK_MAX_LON);
    let czoom = zoom.max(MK_MIN_ZOOM);

    MAP_STATE.with(|cell| {
        if let Some(h) = cell.borrow().as_ref() {
            h.map.set_view(&lat_lon(clat, clon), czoom);
        }
    });
}

pub fn draw_city_map(data: CityMapDataDTO) {
    let is_ready = MAP_STATE.with(|cell| cell.borrow().is_some());
    if !is_ready {
        if let Some(win) = web_sys::window() {
            let cb = Closure::once_into_js(move || draw_city_map(data));
            let _ = win.request_animation_frame(cb.unchecked_ref());
        }
        return;
    }

    MAP_STATE.with(|cell| {
        let mut borrowed = cell.borrow_mut();
        let Some(h) = borrowed.as_mut() else {
            return;
        };

        h.city_layer.clear_layers();
        h.territories.clear();

        for t in &data.territories {
            let Ok(raw_poly) = serde_json::to_string(&t.polygon_geojson) else {
                continue;
            };
            let Ok(js_poly) = JSON::parse(&raw_poly) else {
                continue;
            };

            let color = team_hex(t.owner_team_id.as_deref());
            let style = Object::new();
            set_prop(&style, "color", color);
            set_prop(&style, "weight", 2_i32);
            set_prop(&style, "fillColor", color);
            set_prop(&style, "fillOpacity", 0.28_f64);

            let geo_opts = Object::new();
            set_prop(&geo_opts, "style", style);

            let popup = format!("<strong>{}</strong>", t.name);
            let layer = l_geo_json(&js_poly, &geo_opts)
                .bind_geo_popup(&popup)
                .add_geo_to(&h.city_layer);
            h.territories.insert(t.id.clone(), layer);
        }

        let lm_opts = Object::new();
        set_prop(&lm_opts, "radius", 5_i32);
        set_prop(&lm_opts, "color", "#ffffff");
        set_prop(&lm_opts, "weight", 1_i32);
        set_prop(&lm_opts, "fillColor", "#38bdf8");
        set_prop(&lm_opts, "fillOpacity", 0.9_f64);

        for lm in &data.landmarks {
            let popup = format!("{} ({})", lm.name, lm.category);
            l_circle_marker(&lat_lon(lm.lat, lm.lon), &lm_opts)
                .bind_marker_popup(&popup)
                .add_marker_to(&h.city_layer);
        }
    });
}

pub fn update_territory_owners(owners: &HashMap<String, Option<String>>) {
    MAP_STATE.with(|cell| {
        let borrowed = cell.borrow();
        let Some(h) = borrowed.as_ref() else {
            return;
        };

        for (tid, team) in owners {
            if let Some(layer) = h.territories.get(tid) {
                let color = team_hex(team.as_deref());
                let style = Object::new();
                set_prop(&style, "color", color);
                set_prop(&style, "fillColor", color);
                layer.set_geo_style(&style);
            }
        }
    });
}

pub fn update_heatmap(cells: &[[f64; 3]]) {
    MAP_STATE.with(|cell| {
        let borrowed = cell.borrow();
        let Some(h) = borrowed.as_ref() else {
            return;
        };

        let arr = Array::new();
        for c in cells {
            let pt = Array::of3(
                &JsValue::from_f64(c[0]),
                &JsValue::from_f64(c[1]),
                &JsValue::from_f64(c[2]),
            );
            arr.push(&pt);
        }
        h.heat_layer.set_heat_points(&arr);
    });
}

pub fn render_rare_items(items: &[&RareItemDTO]) {
    MAP_STATE.with(|cell| {
        let borrowed = cell.borrow();
        let Some(h) = borrowed.as_ref() else {
            return;
        };
        h.rare_layer.clear_layers();

        let opts = Object::new();
        set_prop(&opts, "radius", 9_i32);
        set_prop(&opts, "color", "#fef08a");
        set_prop(&opts, "fillColor", "#f97316");
        set_prop(&opts, "fillOpacity", 0.95_f64);

        let tip_opts = Object::new();
        set_prop(&tip_opts, "permanent", true);

        for r in items {
            let label = format!("Rare +{} ({}s)", r.bonus, r.ttl_sec);
            l_circle_marker(&lat_lon(r.latitude, r.longitude), &opts)
                .bind_tooltip(&label, &tip_opts)
                .add_marker_to(&h.rare_layer);
        }
    });
}
