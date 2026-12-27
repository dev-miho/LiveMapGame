mod bindings;

use bindings::*;
use js_sys::{Array, Object, Reflect};
use shared::RareItemDTO;
use std::cell::RefCell;
use wasm_bindgen::{JsCast, closure::Closure, prelude::*};

pub const MK_MIN_LAT: f64 = 40.80;
pub const MK_MIN_LON: f64 = 20.40;
pub const MK_MAX_LAT: f64 = 42.40;
pub const MK_MAX_LON: f64 = 23.08;
pub const MK_MIN_ZOOM: i32 = 8;

struct MapHandles {
    map: LeafletMap,
    rare_layer: LayerGroup,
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

            let rare_layer = l_layer_group().add_group_to(&map);
            *cell.borrow_mut() = Some(MapHandles { map, rare_layer });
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
