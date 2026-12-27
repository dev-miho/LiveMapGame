use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    pub type LeafletMap;
    pub type TileLayer;
    pub type LayerGroup;
    pub type CircleMarker;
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

    #[wasm_bindgen(method, js_name = addTo)]
    pub fn add_marker_to(this: &CircleMarker, group: &LayerGroup) -> CircleMarker;
}
