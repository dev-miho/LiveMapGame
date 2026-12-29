use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    pub type LeafletMap;
    pub type TileLayer;
    pub type LayerGroup;
    pub type CircleMarker;
    pub type GeoJsonLayer;
    pub type HeatLayer;
    pub type LatLngBounds;

    #[wasm_bindgen(js_namespace = L, js_name = latLngBounds)]
    pub fn l_lat_lng_bounds(sw: &JsValue, ne: &JsValue) -> LatLngBounds;

    #[wasm_bindgen(js_namespace = L, js_name = map)]
    pub fn l_map(id: &str, opts: &JsValue) -> LeafletMap;

    #[wasm_bindgen(js_namespace = L, js_name = tileLayer)]
    pub fn l_tile_layer(url: &str, opts: &JsValue) -> TileLayer;

    #[wasm_bindgen(js_namespace = L, js_name = layerGroup)]
    pub fn l_layer_group() -> LayerGroup;

    #[wasm_bindgen(js_namespace = L, js_name = circleMarker)]
    pub fn l_circle_marker(latlng: &JsValue, opts: &JsValue) -> CircleMarker;

    #[wasm_bindgen(js_namespace = L, js_name = geoJSON)]
    pub fn l_geo_json(geojson: &JsValue, opts: &JsValue) -> GeoJsonLayer;

    #[wasm_bindgen(js_namespace = L, js_name = heatLayer)]
    pub fn l_heat_layer(latlngs: &JsValue, opts: &JsValue) -> HeatLayer;

    #[wasm_bindgen(method, js_name = setView)]
    pub fn set_view(this: &LeafletMap, center: &JsValue, zoom: i32) -> LeafletMap;

    #[wasm_bindgen(method, js_name = addTo)]
    pub fn add_tile_to(this: &TileLayer, map: &LeafletMap) -> TileLayer;

    #[wasm_bindgen(method, js_name = addTo)]
    pub fn add_group_to(this: &LayerGroup, map: &LeafletMap) -> LayerGroup;

    #[wasm_bindgen(method, js_name = clearLayers)]
    pub fn clear_layers(this: &LayerGroup);

    #[wasm_bindgen(method, js_name = bindTooltip)]
    pub fn bind_tooltip(this: &CircleMarker, content: &str, opts: &JsValue) -> CircleMarker;

    #[wasm_bindgen(method, js_name = bindPopup)]
    pub fn bind_marker_popup(this: &CircleMarker, content: &str) -> CircleMarker;

    #[wasm_bindgen(method, js_name = addTo)]
    pub fn add_marker_to(this: &CircleMarker, group: &LayerGroup) -> CircleMarker;

    #[wasm_bindgen(method, js_name = bindPopup)]
    pub fn bind_geo_popup(this: &GeoJsonLayer, content: &str) -> GeoJsonLayer;

    #[wasm_bindgen(method, js_name = addTo)]
    pub fn add_geo_to(this: &GeoJsonLayer, group: &LayerGroup) -> GeoJsonLayer;

    #[wasm_bindgen(method, js_name = setStyle)]
    pub fn set_geo_style(this: &GeoJsonLayer, style: &JsValue) -> GeoJsonLayer;

    #[wasm_bindgen(method, js_name = addTo)]
    pub fn add_heat_to(this: &HeatLayer, map: &LeafletMap) -> HeatLayer;

    #[wasm_bindgen(method, js_name = setLatLngs)]
    pub fn set_heat_points(this: &HeatLayer, latlngs: &JsValue) -> HeatLayer;
}
