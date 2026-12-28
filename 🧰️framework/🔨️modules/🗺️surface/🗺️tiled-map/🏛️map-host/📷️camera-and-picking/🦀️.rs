//! 📷️ MapHost policy wiring, camera, level-of-detail queries, tile cache, interaction commit, uploads, pointer input and feature picking.
//!
//! First half of `impl MapHost`; the second half lives in `host_scene`.

use super::*;

/// 🔬️ The deepest zoom focusing a line or area uses, about 0.07° of longitude across 800 px.
const FOCUS_ZOOM_MAX: f64 = 2_000_000.0;

// #region 🔖️CameraAndPicking
// #region 🔖️MapContent
impl MapHost {
    pub fn new() -> Self {
        Self::default()
    }

    /// 🧩️ A host rendering by `extension`'s policy.
    pub fn with_extension(extension: Arc<dyn MapExtension>) -> Self {
        let mut host = Self::default();
        host.set_extension(extension);
        host
    }

    /// 🔁️ Replaces the domain extension (and with it the policy), invalidating the vector-scene cache.
    pub fn set_extension(&mut self, extension: Arc<dyn MapExtension>) {
        self.extension = extension;
        self.policy_revision = self.policy_revision.wrapping_add(1);
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
    }

    pub fn extension(&self) -> &dyn MapExtension {
        self.extension.as_ref()
    }

    pub fn policy(&self) -> &dyn MapPolicy {
        self.extension.policy()
    }

    /// 📌️ The requested pinned band id, while the policy declares it.
    pub fn pinned_band_id(&self) -> Option<&str> {
        self.forced_lod_id.as_deref().filter(|id| self.policy().band_index(id).is_some())
    }

    /// 🌐️ Visible longitude span of the viewport, in degrees.
    pub fn viewport_span_degrees(&self) -> f64 {
        viewport_lon_span_degrees(&self.camera, &self.viewport)
    }

    fn color_from_json_rgba8(arr: &[serde_json::Value]) -> Option<Color> {
        let r = u8::try_from(arr.first()?.as_u64().unwrap_or(0).min(255)).ok()?;
        let g = u8::try_from(arr.get(1)?.as_u64().unwrap_or(0).min(255)).ok()?;
        let b = u8::try_from(arr.get(2)?.as_u64().unwrap_or(0).min(255)).ok()?;
        let a = u8::try_from(arr.get(3).and_then(|x| x.as_u64()).unwrap_or(255).min(255)).ok()?;
        Some(Color::from_rgba8(r, g, b, a))
    }

    fn apply_theme_field(next: &mut MapPalette, v: &serde_json::Value, key: &str, assign: impl FnOnce(&mut MapPalette, Color)) {
        if let Some(arr) = v.get(key).and_then(|x| x.as_array()) {
            if let Some(c) = Self::color_from_json_rgba8(arr) {
                assign(next, c);
            }
        }
    }

    pub fn set_map_theme_from_json(&mut self, json: &str) -> Result<(), FrameworkSurfaceTiledMapError> {
        let v: serde_json::Value = serde_json::from_str(json)?;
        let mut next = self.theme;
        Self::apply_theme_field(&mut next, &v, "surfaceClear", |t, c| t.surface_clear = c);
        Self::apply_theme_field(&mut next, &v, "landFill", |t, c| (t.land_fill, t.ice_fill) = (c, ice_of(c)));
        Self::apply_theme_field(&mut next, &v, "iceFill", |t, c| t.ice_fill = c);
        Self::apply_theme_field(&mut next, &v, "landStroke", |t, c| {
            let rgba = c.to_rgba8();
            t.land_stroke = Color::from_rgba8(rgba.r, rgba.g, rgba.b, 0);
        });
        Self::apply_theme_field(&mut next, &v, "labelFill", |t, c| t.label_fill = c);
        Self::apply_theme_field(&mut next, &v, "labelHalo", |t, c| t.label_halo = c);
        Self::apply_theme_field(&mut next, &v, "regionFill", |t, c| t.region_fill = c);
        Self::apply_theme_field(&mut next, &v, "regionStroke", |t, c| t.region_stroke = c);
        Self::apply_theme_field(&mut next, &v, "routeStroke", |t, c| t.route_stroke = c);
        Self::apply_theme_field(&mut next, &v, "positionFill", |t, c| t.position_fill = c);
        Self::apply_theme_field(&mut next, &v, "positionStroke", |t, c| t.position_stroke = c);
        Self::apply_theme_field(&mut next, &v, "selectionStroke", |t, c| t.selection_stroke = c);
        Self::apply_theme_field(&mut next, &v, "hoverStroke", |t, c| t.hover_stroke = c);
        self.theme = next;
        Ok(())
    }

    pub fn set_size(&mut self, width: u32, height: u32, dpr: f64) {
        self.viewport.set_size(width, height, dpr);
        self.clamp_camera_to_world();
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
    }

    pub fn fit_world_camera(&mut self) {
        self.camera = projection::default_world_camera(&self.viewport);
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
    }

    pub fn clamp_camera_to_world(&mut self) {
        clamp_camera_to_world_bounds(&mut self.camera, &self.viewport);
    }

    /// 🖼️ Resolves a framing request against this window's size ([`framing_camera`]); `true` when the camera moved.
    pub fn frame_camera(&mut self, centre_and_max_zoom: [f64; 3], span: [f64; 2], keep: bool, focus: bool) -> bool {
        let Some(framed) = framing_camera(&self.camera, &self.viewport, centre_and_max_zoom, span, keep, focus) else { return false };
        self.set_camera(framed.x, framed.y, framed.zoom);
        true
    }

    /// 🎞️ Applies a scene camera: a plain `{x,y,zoom}` as it is, one carrying `span` (and `keep`, `focus`) as a framing request.
    pub fn apply_camera_json(&mut self, json: &str) -> bool {
        let Ok(camera) = serde_json::from_str::<serde_json::Value>(json) else { return false };
        let number = |key: &str| camera.get(key).and_then(serde_json::Value::as_f64);
        let (Some(x), Some(y), Some(zoom)) = (number("x"), number("y"), number("zoom")) else { return false };
        match camera.get("span").and_then(serde_json::Value::as_array).and_then(|span| Some([span.first()?.as_f64()?, span.get(1)?.as_f64()?])) {
            Some(span) => {
                let flag = |key: &str| camera.get(key).and_then(serde_json::Value::as_bool).unwrap_or(false);
                self.frame_camera([x, y, zoom], span, flag("keep"), flag("focus"));
            }
            None => self.set_camera(x, y, zoom),
        }
        true
    }

    pub fn camera_json(&self) -> String {
        serde_json::json!({
            "x": self.camera.x,
            "y": self.camera.y,
            "zoom": self.camera.zoom,
        })
        .to_string()
    }

    pub fn current_lod_json(&self) -> String {
        let policy = self.policy();
        let pinned = self.pinned_band_id();
        let span_deg = viewport_lon_span_degrees(&self.camera, &self.viewport);
        let band = policy.band(policy.band_for_span(span_deg, pinned));
        serde_json::json!({
            "id": band.id,
            "name": band.name,
            "description": band.description,
            "tileZ": self.pick_raster_tile_zoom(),
            "spanDeg": span_deg,
            "mode": pinned.unwrap_or(MAP_LOD_MODE_AUTOMATIC),
        })
        .to_string()
    }

    pub fn visible_tiles_json(&self) -> String {
        let z = self.pick_raster_tile_zoom();
        let list = tiles::visible_tiles(&self.camera, &self.viewport, z);
        let rows: Vec<serde_json::Value> = list.iter().map(|(tz, tx, ty)| serde_json::json!({ "z": tz, "x": tx, "y": ty, "key": tiles::tile_key(*tz, *tx, *ty) })).collect();
        serde_json::to_string(&rows).unwrap_or_else(|_| "[]".into())
    }

    pub fn visible_vector_tiles_json(&self) -> String {
        if !vector_tiles_available_at_camera_zoom(self.camera.zoom) {
            return "[]".into();
        }
        let z = self.pick_vector_tile_zoom();
        let list = tiles::visible_tiles(&self.camera, &self.viewport, z);
        let rows: Vec<serde_json::Value> = list.iter().map(|(tz, tx, ty)| serde_json::json!({ "z": tz, "x": tx, "y": ty, "key": tiles::tile_key(*tz, *tx, *ty) })).collect();
        serde_json::to_string(&rows).unwrap_or_else(|_| "[]".into())
    }

    pub fn visible_raster_tile_cursor(&self) -> tiles::VisibleTileCursor {
        tiles::visible_tile_cursor(&self.camera, &self.viewport, self.pick_raster_tile_zoom())
    }

    pub fn visible_vector_tile_cursor(&self) -> Option<tiles::VisibleTileCursor> {
        vector_tiles_available_at_camera_zoom(self.camera.zoom).then(|| tiles::visible_tile_cursor(&self.camera, &self.viewport, self.pick_vector_tile_zoom()))
    }

    /// 🚦️ Allocation-free dirty signal for the raster tile set — changes if and only if the visible
    /// tile range changes, so JS can poll it every frame instead of string-comparing `visible_tiles_json`.
    pub fn visible_tiles_revision(&self) -> u64 {
        tile_range_revision(&self.visible_raster_tile_cursor())
    }

    /// 🚦️ Same as [`Self::visible_tiles_revision`] for the vector tile set. Returns the sentinel `0`
    /// exactly when vector tiles are unavailable at the current camera zoom (mirrors
    /// `visible_vector_tiles_json`'s `"[]"` case).
    pub fn visible_vector_tiles_revision(&self) -> u64 {
        match self.visible_vector_tile_cursor() {
            Some(cursor) => tile_range_revision(&cursor),
            None => 0,
        }
    }

    /// 🛰️ One-tile prefetch ring outside the visible raster set, same row shape as
    /// [`Self::visible_tiles_json`], capped so `visible + prefetch <= MAX_VISIBLE_TILE_REQUESTS`.
    pub fn prefetch_tiles_json(&self) -> String {
        let z = self.pick_raster_tile_zoom();
        let visible = tiles::visible_tiles(&self.camera, &self.viewport, z);
        let bounds = tiles::visible_tile_cursor(&self.camera, &self.viewport, z).bounds();
        let n = 2.0_f64.powi(z as i32) as u32;
        let cap = MAX_VISIBLE_TILE_REQUESTS.saturating_sub(visible.len());
        let ring = tiles::prefetch_ring_tiles(bounds, &visible, z, n, cap);
        let rows: Vec<serde_json::Value> = ring.iter().map(|(tz, tx, ty)| serde_json::json!({ "z": tz, "x": tx, "y": ty, "key": tiles::tile_key(*tz, *tx, *ty) })).collect();
        serde_json::to_string(&rows).unwrap_or_else(|_| "[]".into())
    }

    /// 🛰️ Same as [`Self::prefetch_tiles_json`] for the vector tile set. Returns `"[]"` when vector
    /// tiles are unavailable at the current camera zoom.
    pub fn prefetch_vector_tiles_json(&self) -> String {
        if !vector_tiles_available_at_camera_zoom(self.camera.zoom) {
            return "[]".into();
        }
        let z = self.pick_vector_tile_zoom();
        let visible = tiles::visible_tiles(&self.camera, &self.viewport, z);
        let bounds = tiles::visible_tile_cursor(&self.camera, &self.viewport, z).bounds();
        let n = 2.0_f64.powi(z as i32) as u32;
        let cap = MAX_VISIBLE_TILE_REQUESTS.saturating_sub(visible.len());
        let ring = tiles::prefetch_ring_tiles(bounds, &visible, z, n, cap);
        let rows: Vec<serde_json::Value> = ring.iter().map(|(tz, tx, ty)| serde_json::json!({ "z": tz, "x": tx, "y": ty, "key": tiles::tile_key(*tz, *tx, *ty) })).collect();
        serde_json::to_string(&rows).unwrap_or_else(|_| "[]".into())
    }

    pub fn interaction_revision(&self) -> u64 {
        self.interaction_revision
    }

    pub fn set_render_mode(&mut self, mode: &str) {
        let next = MapTileMode::parse(mode);
        if self.render_mode != next {
            self.render_mode = next;
            self.interaction_revision = self.interaction_revision.wrapping_add(1);
        }
    }

    /// 🌈️ Requests the policy style preset `style`; an id the policy does not declare paints its first preset.
    pub fn set_vector_style(&mut self, style: &str) {
        self.vector_style = style.to_string();
    }

    /// 🎨️ The style preset the host paints with.
    pub fn style_preset(&self) -> &MapStylePreset {
        self.policy().style_preset(&self.vector_style)
    }

    /// 🔽️ [`MAP_LOD_MODE_AUTOMATIC`] or a band id; the id is kept even before the policy that declares it arrives, and pins only once it does.
    pub fn set_lod_mode(&mut self, mode: &str) {
        self.forced_lod_id = (mode != MAP_LOD_MODE_AUTOMATIC).then(|| mode.to_string());
    }

    /// 👁️ Replaces the per-toggle visibility with a `{ "<toggle key>": bool }` object; an absent key is visible.
    pub fn set_layer_visibility_from_json(&mut self, json: &str) -> Result<(), FrameworkSurfaceTiledMapError> {
        self.layer_switches.visibility = serde_json::from_str(json)?;
        Ok(())
    }

    pub fn layer_visibility_json(&self) -> String {
        serde_json::to_string(&self.layer_switches.visibility).unwrap_or_else(|_| "{}".into())
    }

    /// 📏️ Replaces the per-toggle weights with a `{ "<toggle key>": number }` object, clamped to the slider range; an absent key weighs 1.0.
    pub fn set_layer_stroke_scale_from_json(&mut self, json: &str) -> Result<(), FrameworkSurfaceTiledMapError> {
        self.layer_switches.weights = MapLayerSwitches::sanitized_weights(serde_json::from_str(json)?);
        Ok(())
    }

    pub fn layer_stroke_scale_json(&self) -> String {
        serde_json::to_string(&self.layer_switches.weights).unwrap_or_else(|_| "{}".into())
    }

    /// 👀️ Whether `target` paints under the policy's toggles and the current switches.
    pub fn layer_visible(&self, target: &MapLayerTarget) -> bool {
        self.layer_switches.visible(self.policy(), target)
    }

    /// ⚖️ The weight `target` paints with under the policy's toggles and the current switches.
    pub fn layer_weight(&self, target: &MapLayerTarget) -> f64 {
        self.layer_switches.weight(self.policy(), target)
    }

    /// 🖼️ The raster tile z of the view; image mode has nothing but pictures, so it never goes below the ideal one.
    pub fn pick_raster_tile_zoom(&self) -> u32 {
        let policy = self.policy();
        let z = tiles::pick_zoom(&self.camera, &self.viewport, policy, self.pinned_band_id());
        if !matches!(self.render_mode, MapTileMode::Image) {
            return z;
        }
        z.max(tiles::fit_zoom(&self.camera, &self.viewport, map_view_facts(&self.camera, &self.viewport, policy).ideal_tile_z))
    }

    pub fn pick_vector_tile_zoom(&self) -> u32 {
        let policy = self.policy();
        tiles::fit_zoom(&self.camera, &self.viewport, policy.vector_tile_z_target(map_view_facts(&self.camera, &self.viewport, policy), self.pick_raster_tile_zoom()))
    }

    pub fn render_mode_str(&self) -> &'static str {
        match self.render_mode {
            MapTileMode::Image => "image",
            MapTileMode::Vector => "vector",
            MapTileMode::Combined => "combined",
        }
    }

    pub fn vector_style_str(&self) -> &str {
        &self.style_preset().id
    }

    pub(super) fn retain_tiles_for_keys(&mut self, pinned: &std::collections::BTreeSet<String>) {
        retain_recent_tiles(&mut self.tiles.tile_images, self.tiles.raster_touch.get_mut(), pinned);
    }

    pub(super) fn retain_vector_tiles_for_keys(&mut self, pinned: &std::collections::BTreeSet<String>) {
        retain_recent_tiles(&mut self.tiles.vector_tiles, self.tiles.vector_touch.get_mut(), pinned);
    }

    pub fn set_camera(&mut self, x: f64, y: f64, zoom: f64) {
        self.set_camera_internal(x, y, zoom, true);
    }

    /// 📷️ Returns the live map camera as `[x, y, zoom]`.
    pub fn camera(&self) -> [f64; 3] {
        [self.camera.x, self.camera.y, self.camera.zoom]
    }

    /// 🔇️ Updates the live camera without appending a camera event during a gesture.
    pub fn set_camera_silent(&mut self, x: f64, y: f64, zoom: f64) {
        self.set_camera_internal(x, y, zoom, false);
    }

    fn set_camera_internal(&mut self, x: f64, y: f64, zoom: f64, emit_event: bool) {
        self.camera.x = x;
        self.camera.y = y;
        self.camera.zoom = zoom;
        self.clamp_camera_to_world();
        if emit_event {
            self.push_event("camera", serde_json::json!({ "x": self.camera.x, "y": self.camera.y, "zoom": self.camera.zoom }));
        }
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
    }

    pub fn wheel_screen(&mut self, sx: f64, sy: f64, delta_y: f64) {
        map_wheel_screen(&mut self.camera, &self.viewport, sx, sy, delta_y);
        self.clamp_camera_to_world();
        self.push_event("camera", serde_json::json!({ "x": self.camera.x, "y": self.camera.y, "zoom": self.camera.zoom }));
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
    }

    pub fn plan_interaction(&self, intent: MapInteractionIntent) -> MapInteractionPlan {
        let mut next_camera = self.camera.clone();
        let mut next_interaction = self.interaction.clone();
        let mut emit_camera = false;
        match intent {
            MapInteractionIntent::Wheel { sx, sy, delta_y } => {
                map_wheel_screen(&mut next_camera, &self.viewport, sx, sy, delta_y);
                clamp_camera_to_world_bounds(&mut next_camera, &self.viewport);
                emit_camera = true;
            }
            MapInteractionIntent::PointerDown { sx, sy, button } => {
                if button == 1 {
                    next_interaction = MapInteraction::Pan { origin: self.camera.clone(), start_screen: Point::new(sx, sy) };
                }
            }
            MapInteractionIntent::PointerMove { sx, sy } => {
                if let MapInteraction::Pan { origin, start_screen } = &self.interaction {
                    let dx = (sx - start_screen.x) / self.camera.zoom;
                    let dy = (sy - start_screen.y) / self.camera.zoom;
                    next_camera.x = origin.x - dx;
                    next_camera.y = origin.y - dy;
                    clamp_camera_to_world_bounds(&mut next_camera, &self.viewport);
                }
            }
            MapInteractionIntent::PointerUp { sx, sy } => {
                if let MapInteraction::Pan { start_screen, .. } = &self.interaction {
                    let dx = sx - start_screen.x;
                    let dy = sy - start_screen.y;
                    emit_camera = (dx * dx + dy * dy).sqrt() >= 6.0;
                }
                next_interaction = MapInteraction::None;
            }
            MapInteractionIntent::Camera { x, y, zoom } => {
                (next_camera.x, next_camera.y, next_camera.zoom) = (x, y, zoom);
                clamp_camera_to_world_bounds(&mut next_camera, &self.viewport);
                emit_camera = true;
            }
        }
        MapInteractionPlan { revision: self.interaction_revision, expected_camera: self.camera.clone(), expected_interaction: self.interaction.clone(), next_camera, next_interaction, emit_camera }
    }

    pub fn commit_interaction(&mut self, plan: MapInteractionPlan) -> bool {
        if !self.can_commit_interaction(&plan) {
            return false;
        }
        self.camera = plan.next_camera;
        self.interaction = plan.next_interaction;
        if plan.emit_camera {
            self.push_event("camera", serde_json::json!({ "x": self.camera.x, "y": self.camera.y, "zoom": self.camera.zoom }));
        }
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
        true
    }

    pub fn can_commit_interaction(&self, plan: &MapInteractionPlan) -> bool {
        self.interaction_revision == plan.revision && map_camera_matches(&self.camera, &plan.expected_camera) && map_interaction_matches(&self.interaction, &plan.expected_interaction)
    }

    pub fn cancel_interaction(&mut self) -> bool {
        if matches!(self.interaction, MapInteraction::None) {
            return false;
        }
        self.interaction = MapInteraction::None;
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
        true
    }

    pub fn upload_tile(&mut self, z: u32, x: u32, y: u32, png_bytes: &[u8]) -> Result<(), FrameworkSurfaceTiledMapError> {
        let key = tiles::tile_key(z, x, y);
        if self.tiles.tile_images.contains_key(&key) {
            self.tiles.touch_raster(&key);
            return Ok(());
        }
        let decoded = semio_framework_pixels::decode_png(png_bytes)?;
        let image = RasterImage::rgba8(decoded.width, decoded.height, Arc::new(decoded.pixels));
        self.tiles.touch_raster(&key);
        self.tiles.tile_images.insert(key, Arc::new(image));
        Ok(())
    }

    pub fn upload_vector_tile(&mut self, z: u32, x: u32, y: u32, pbf_bytes: &[u8]) -> Result<(), FrameworkSurfaceTiledMapError> {
        let key = tiles::tile_key(z, x, y);
        if self.tiles.vector_tiles.contains_key(&key) {
            self.tiles.touch_vector(&key);
            return Ok(());
        }
        let tile = vector_tiles::decode_mvt(pbf_bytes)?;
        self.tiles.touch_vector(&key);
        self.tiles.vector_tiles.insert(key, tile);
        Ok(())
    }

    /// 📨️ Mirrors the overlay features, keeping the overlay caches when none changed; a `policy` member that differs from the current policy replaces the extension with a [`DefaultMapExtension`] carrying it.
    pub fn sync_map_json(&mut self, json: &str) -> Result<(), FrameworkSurfaceTiledMapError> {
        let sync: MapSyncJson = serde_json::from_str(json)?;
        if let Some(descriptor) = sync.policy {
            if self.policy().descriptor() != &descriptor {
                self.set_extension(Arc::new(DefaultMapExtension::with_policy(DescribedMapPolicy::new(descriptor))));
            }
        }
        self.edit.set_editing(sync.editing.unwrap_or_default());
        let order: std::collections::BTreeMap<String, Vec<String>> = sync
            .overlays
            .iter()
            .map(|(layer, features)| {
                let mut seen = std::collections::HashSet::new();
                (layer.clone(), features.iter().filter(|feature| seen.insert(feature.id.as_str())).map(|feature| feature.id.clone()).collect())
            })
            .collect();
        let layers: std::collections::BTreeMap<String, std::collections::BTreeMap<String, MapOverlayFeature>> = sync.overlays.into_iter().map(|(layer, features)| (layer, features.into_iter().map(|feature| (feature.id.clone(), feature)).collect())).collect();
        if layers != self.overlays.layers || order != self.overlay_order {
            self.overlays.layers = layers;
            self.overlay_order = order;
            self.overlay_index = std::cell::OnceCell::new();
            self.overlay_revision = self.overlay_revision.wrapping_add(1);
        }
        Ok(())
    }

    pub fn drain_events_json(&mut self) -> String {
        let out = std::mem::take(&mut self.events);
        serde_json::to_string(&out).unwrap_or_else(|_| "[]".into())
    }

    pub fn pointer_down_screen(&mut self, sx: f64, sy: f64, button: u8) {
        if button != 1 {
            return;
        }
        self.interaction = MapInteraction::Pan { origin: self.camera.clone(), start_screen: Point::new(sx, sy) };
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
    }

    pub fn pointer_move_screen(&mut self, sx: f64, sy: f64) {
        let MapInteraction::Pan { origin, start_screen } = self.interaction.clone() else {
            return;
        };
        let dx = (sx - start_screen.x) / self.camera.zoom;
        let dy = (sy - start_screen.y) / self.camera.zoom;
        self.camera.x = origin.x - dx;
        self.camera.y = origin.y - dy;
        self.clamp_camera_to_world();
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
    }

    pub fn pointer_up_screen(&mut self, sx: f64, sy: f64) {
        if matches!(self.interaction, MapInteraction::Pan { .. }) {
            let click = if let MapInteraction::Pan { start_screen, .. } = &self.interaction {
                let dx = sx - start_screen.x;
                let dy = sy - start_screen.y;
                (dx * dx + dy * dy).sqrt() < 6.0
            } else {
                false
            };
            if !click {
                self.push_event("camera", serde_json::json!({ "x": self.camera.x, "y": self.camera.y, "zoom": self.camera.zoom }));
            }
        }
        self.interaction = MapInteraction::None;
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
    }

    /// 🌐️ The place under screen point `(sx, sy)` as `[lon, lat]`, or `null` when the point lies off the projected world.
    pub fn lon_lat_at_screen_json(&self, sx: f64, sy: f64) -> String {
        let world = map_viewport::screen_to_world(&self.camera, &self.viewport, Point::new(sx, sy));
        let (lon, lat) = projection::world_to_lonlat(world.x, world.y);
        if !(-180.0..=180.0).contains(&lon) || !(-projection::MAX_LAT..=projection::MAX_LAT).contains(&lat) {
            return "null".into();
        }
        serde_json::json!([lon, lat]).to_string()
    }

    /// 🖥️ Screen points of one overlay feature's coordinates through the live camera.
    fn overlay_screen_points(&self, feature: &MapOverlayFeature) -> Vec<Point> {
        feature.coordinates.iter().map(|[lon, lat]| map_viewport::world_to_screen(&self.camera, &self.viewport, projection::lonlat_to_world(*lon, *lat))).collect()
    }

    fn screen_ring(&self, ring: &[Point]) -> Vec<Point> {
        ring.iter().map(|world| map_viewport::world_to_screen(&self.camera, &self.viewport, *world)).collect()
    }

    /// 🎯️ The pickable overlay layers (those with a granularity), in declaration order.
    pub fn pickable_overlays(&self) -> impl Iterator<Item = &MapOverlayLayer> {
        self.policy().overlay_layers().iter().filter(|layer| layer.granularity.is_some())
    }

    /// 📍️ The grid over the current overlay features.
    pub(crate) fn overlay_index(&self) -> &OverlayIndex {
        self.overlay_index.get_or_init(|| OverlayIndex::build(&self.overlays))
    }

    /// 📦️ World bounds of the screen box around `points`, grown by `pad` pixels on every side.
    pub(crate) fn world_bounds_of_screen(&self, points: &[Point], pad: f64) -> WorldBounds {
        let (min, max) = points.iter().fold((Point::new(f64::INFINITY, f64::INFINITY), Point::new(f64::NEG_INFINITY, f64::NEG_INFINITY)), |(min, max), p| (Point::new(min.x.min(p.x), min.y.min(p.y)), Point::new(max.x.max(p.x), max.y.max(p.y))));
        WorldBounds::of([Point::new(min.x - pad, min.y - pad), Point::new(max.x + pad, max.y + pad)].map(|corner| map_viewport::screen_to_world(&self.camera, &self.viewport, corner)))
    }

    /// 🎯️ The nearest pickable overlay feature within its layer's hit radius as `{ "kind": <granularity>, "id" }`, a cluster as `{ "kind": "cluster", "id": <first member>, "count", "camera": [x, y, zoom] }`, or `null`; a marker is as near as its drawn disc, markers, lines and area edges beat the interior of an area, and the topmost (last declared) layer wins a tie.
    pub fn hit_test_feature_json(&self, sx: f64, sy: f64) -> String {
        let mut best: Option<(&str, &str, (bool, f64), Option<(&Marker, f64)>)> = None;
        let layout = self.overlay_layout();
        for (layer_index, layer) in self.policy().overlay_layers().iter().enumerate().rev() {
            let Some(granularity) = layer.granularity.as_deref() else {
                continue;
            };
            if layer.geometry == MapOverlayGeometry::Point {
                let Some(order) = self.overlay_order.get(&layer.id) else {
                    continue;
                };
                for marker in layout.markers.iter().filter(|marker| marker.layer == layer_index) {
                    let at = map_viewport::world_to_screen(&self.camera, &self.viewport, marker.world);
                    let distance = (at.x - sx).hypot(at.y - sy);
                    let reach = if marker.count > 1 { layer.hit_radius_px.max(marker.radius) } else { layer.hit_radius_px };
                    let id = order[marker.feature].as_str();
                    let gap = (false, (distance - marker.radius).max(0.0));
                    if distance <= reach && best.is_none_or(|(kind, nearest, rank, held)| gap < rank || (kind == granularity && gap == rank && held.is_some_and(|(_, centre)| (distance, id) < (centre, nearest)))) {
                        best = Some((granularity, id, gap, Some((marker, distance))));
                    }
                }
                continue;
            }
            let query = self.world_bounds_of_screen(&[Point::new(sx, sy)], layer.hit_radius_px.max(0.0) + 1.0);
            for entry in self.overlay_index().candidates(&layer.id, query) {
                let points = self.screen_ring(&entry.world);
                let holes: Vec<Vec<Point>> = entry.holes.iter().map(|hole| self.screen_ring(hole)).collect();
                let Some(distance) = map_overlay_distance(layer.geometry, &points, &holes, sx, sy) else {
                    continue;
                };
                let rank = (layer.geometry == MapOverlayGeometry::Area && distance == 0.0, distance);
                if distance <= layer.hit_radius_px && best.is_none_or(|(_, _, best_rank, _)| rank < best_rank) {
                    best = Some((granularity, entry.id.as_str(), rank, None));
                }
            }
        }
        best.map_or_else(
            || "null".into(),
            |(kind, id, _, marker)| match marker.filter(|(marker, _)| marker.count > 1) {
                Some((marker, _)) => serde_json::json!({ "kind": MAP_CLUSTER_KIND, "id": id, "count": marker.count, "camera": self.cluster_camera(marker) }).to_string(),
                None => serde_json::json!({ "kind": kind, "id": id }).to_string(),
            },
        )
    }

    /// 🧺️ `{ "<pickable layer id>": [ids] }` with one (possibly empty) row per pickable overlay layer, testing only the features near `region`.
    fn overlay_rows_json(&self, region: &[Point], mut admits: impl FnMut(&MapOverlayLayer, &[Point], &[Vec<Point>]) -> bool) -> String {
        let query = self.world_bounds_of_screen(region, 1.0);
        let mut rows = serde_json::Map::new();
        for layer in self.pickable_overlays() {
            let mut ids: std::collections::BTreeMap<String, ()> = self
                .overlay_index()
                .candidates(&layer.id, query)
                .into_iter()
                .filter(|entry| {
                    let points = self.screen_ring(&entry.world);
                    let holes: Vec<Vec<Point>> = entry.holes.iter().map(|hole| self.screen_ring(hole)).collect();
                    let enough = if layer.geometry == MapOverlayGeometry::Point { !points.is_empty() } else { points.len() >= 2 };
                    enough && admits(layer, &points, &holes)
                })
                .map(|entry| (entry.id.clone(), ()))
                .collect();
            if layer.geometry == MapOverlayGeometry::Point && !region.is_empty() {
                ids.extend(self.cluster_members(&layer.id, |at| admits(layer, &[at], &[])));
            }
            rows.insert(layer.id.clone(), ids.into_keys().map(serde_json::Value::String).collect());
        }
        serde_json::Value::Object(rows).to_string()
    }

    pub fn features_in_rect_json(&self, x0: f64, y0: f64, x1: f64, y1: f64, crossing: bool) -> String {
        let (min_x, max_x) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
        let (min_y, max_y) = if y0 <= y1 { (y0, y1) } else { (y1, y0) };
        let inside = |p: &Point| p.x >= min_x && p.x <= max_x && p.y >= min_y && p.y <= max_y;
        self.overlay_rows_json(&[Point::new(min_x, min_y), Point::new(max_x, max_y)], |layer, points, holes| match layer.geometry {
            MapOverlayGeometry::Point => inside(&points[0]),
            MapOverlayGeometry::Line | MapOverlayGeometry::Area => {
                if crossing {
                    map_overlay_outline(layer.geometry, points, holes).iter().any(|edge| map_polyline_intersects_rect(edge, min_x, min_y, max_x, max_y))
                } else {
                    points.iter().all(inside)
                }
            }
        })
    }

    pub fn features_in_polygon_json(&self, points_json: &str, crossing: bool) -> String {
        let polygon: Vec<Point> = serde_json::from_str::<Vec<[f64; 2]>>(points_json).map(|rows| rows.into_iter().map(|[x, y]| Point::new(x, y)).collect()).unwrap_or_default();
        if polygon.len() < 3 {
            return self.overlay_rows_json(&[], |_, _, _| false);
        }
        self.overlay_rows_json(&polygon, |layer, points, holes| match layer.geometry {
            MapOverlayGeometry::Point => map_point_in_polygon(points[0].x, points[0].y, &polygon),
            MapOverlayGeometry::Line | MapOverlayGeometry::Area => {
                if crossing {
                    map_overlay_outline(layer.geometry, points, holes).iter().any(|edge| map_polyline_intersects_polygon(edge, &polygon))
                } else {
                    points.iter().all(|p| map_point_in_polygon(p.x, p.y, &polygon))
                }
            }
        })
    }

    /// 📍️ Screen placement of one pickable feature (`kind` is its layer's granularity): `{ x, y }` for a point, the centroid plus `polyline` for a line or area and, for an area with holes, their rings as `holes`; `null` when unknown.
    pub fn feature_screen_json(&self, kind: &str, id: &str) -> String {
        let Some(layer) = self.policy().overlay_for_granularity(kind) else {
            return "null".into();
        };
        let Some(feature) = self.overlays.feature(&layer.id, id) else {
            return "null".into();
        };
        let points = self.overlay_screen_points(feature);
        if points.is_empty() {
            return "null".into();
        }
        if layer.geometry == MapOverlayGeometry::Point {
            return serde_json::to_string(&serde_json::json!({ "x": points[0].x, "y": points[0].y })).unwrap_or_else(|_| "null".into());
        }
        let n = points.len() as f64;
        let cx = points.iter().map(|p| p.x).sum::<f64>() / n;
        let cy = points.iter().map(|p| p.y).sum::<f64>() / n;
        let polyline: Vec<[f64; 2]> = points.iter().map(|p| [p.x, p.y]).collect();
        let mut placement = serde_json::json!({ "x": cx, "y": cy, "polyline": polyline });
        if layer.geometry == MapOverlayGeometry::Area && !feature.holes.is_empty() {
            let screen = |[lon, lat]: &[f64; 2]| {
                let at = map_viewport::world_to_screen(&self.camera, &self.viewport, projection::lonlat_to_world(*lon, *lat));
                [at.x, at.y]
            };
            placement["holes"] = serde_json::json!(feature.holes.iter().map(|hole| hole.iter().map(screen).collect::<Vec<_>>()).collect::<Vec<_>>());
        }
        serde_json::to_string(&placement).unwrap_or_else(|_| "null".into())
    }

    /// 🕹️ Replaces the deleted `set_selection_json`/`set_hover_json` push-setters. `granularity` is
    /// the domain's currently-active granularity (an overlay layer's granularity, from
    /// `InteractionState::active_granularity`) — the framework's `DomainSelection`/`DomainHover` carry
    /// one flat id list each, scoped to that granularity, so it clears every other granularity's ids
    /// and tags the hover accordingly. Called at render time with the framework's `InteractionState`,
    /// not pushed arbitrarily by app code.
    pub fn sync_interaction(&mut self, granularity: &str, selected_ids: &[String], hovered_id: Option<&str>) {
        let mut selected = std::collections::BTreeMap::new();
        if !selected_ids.is_empty() {
            selected.insert(granularity.to_string(), selected_ids.iter().cloned().collect());
        }
        let hovered_kind = hovered_id.map(|_| granularity.to_string());
        if self.selected != selected || self.hovered_kind != hovered_kind || self.hovered_id.as_deref() != hovered_id {
            self.marks_revision = self.marks_revision.wrapping_add(1);
        }
        self.selected = selected;
        self.hovered_kind = hovered_kind;
        self.hovered_id = hovered_id.map(str::to_string);
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
    }

    /// 🕹️ Applies a scene's `selection_json` (`{ <overlay layer id>: [ids] }`) and `hover_json` (`{ "kind": <granularity>, "id" }` or `null`): the first declared pickable layer with selected ids wins, else the hover's granularity, else the first pickable one; the hover only lands when its kind is that granularity. The twin of React `resolveMapInteractionSync`.
    pub fn sync_interaction_json(&mut self, selection_json: &str, hover_json: &str) {
        let selection = serde_json::from_str::<serde_json::Value>(selection_json).unwrap_or_default();
        let hover = serde_json::from_str::<serde_json::Value>(hover_json).unwrap_or_default();
        let hover_kind = hover.get("kind").and_then(serde_json::Value::as_str).filter(|kind| !kind.is_empty());
        let ids = |layer: &MapOverlayLayer| -> Vec<String> { selection.get(&layer.id).and_then(serde_json::Value::as_array).map(|rows| rows.iter().filter_map(|row| row.as_str().map(str::to_owned)).collect()).unwrap_or_default() };
        let selected = self.pickable_overlays().map(|layer| (layer, ids(layer))).find(|(_, ids)| !ids.is_empty());
        let granularity = selected.as_ref().and_then(|(layer, _)| layer.granularity.clone()).or_else(|| hover_kind.map(str::to_owned)).or_else(|| self.pickable_overlays().find_map(|layer| layer.granularity.clone())).unwrap_or_default();
        let hovered = (hover_kind == Some(granularity.as_str())).then(|| hover.get("id").and_then(serde_json::Value::as_str)).flatten();
        let selected_ids = selected.map(|(_, ids)| ids).unwrap_or_default();
        self.sync_interaction(&granularity, &selected_ids, hovered);
    }

    /// 👻️ World coordinates to surface-local pixels through the map's live camera.
    pub fn world_to_screen_point(&self, wx: f64, wy: f64) -> (f64, f64) {
        let point = map_viewport::world_to_screen(&self.camera, &self.viewport, Point::new(wx, wy));
        (point.x, point.y)
    }

    /// 🔍️ Frames one pickable feature (`kind` is its layer's granularity): centres and zooms in on a point, fits a line or area of at least two coordinates.
    pub fn focus_feature(&mut self, kind: &str, id: &str) -> bool {
        let limits: serde_json::Value = serde_json::from_str(&map_camera_limits_json_for_viewport(&self.viewport)).unwrap_or_default();
        let min_zoom = limits.get("min").and_then(|value| value.as_f64()).unwrap_or(0.05);
        let max_zoom = limits.get("max").and_then(|value| value.as_f64()).unwrap_or(64.0);
        let Some((geometry, coordinates)) = self.policy().overlay_for_granularity(kind).and_then(|layer| self.overlays.feature(&layer.id, id).map(|feature| (layer.geometry, feature.coordinates.clone()))) else {
            return false;
        };
        if geometry == MapOverlayGeometry::Point {
            let Some([lon, lat]) = coordinates.first().copied() else {
                return false;
            };
            let world = projection::lonlat_to_world(lon, lat);
            self.camera.x = world.x;
            self.camera.y = -world.y;
            self.camera.zoom = (self.camera.zoom * 1.75).clamp(min_zoom, max_zoom);
        } else {
            if coordinates.len() < 2 {
                return false;
            }
            let mut min_x = f64::INFINITY;
            let mut max_x = f64::NEG_INFINITY;
            let mut min_y = f64::INFINITY;
            let mut max_y = f64::NEG_INFINITY;
            for [lon, lat] in &coordinates {
                let world = projection::lonlat_to_world(*lon, *lat);
                min_x = min_x.min(world.x);
                max_x = max_x.max(world.x);
                min_y = min_y.min(world.y);
                max_y = max_y.max(world.y);
            }
            let fit = |pixels: f64, span: f64| pixels * 0.55 / span.max(f64::EPSILON);
            self.camera.x = (min_x + max_x) * 0.5;
            self.camera.y = -(min_y + max_y) * 0.5;
            self.camera.zoom = fit(self.viewport.width as f64, max_x - min_x).min(fit(self.viewport.height as f64, max_y - min_y)).min(FOCUS_ZOOM_MAX).clamp(min_zoom, max_zoom);
        }
        self.clamp_camera_to_world();
        self.push_event("camera", serde_json::json!({ "x": self.camera.x, "y": self.camera.y, "zoom": self.camera.zoom }));
        true
    }

    pub fn has_tile(&self, key: &str) -> bool {
        self.tiles.tile_images.contains_key(key)
    }

    pub fn has_vector_tile(&self, key: &str) -> bool {
        self.tiles.vector_tiles.contains_key(key)
    }

    /// 🔎️ One overlay feature by layer id and feature id.
    pub fn overlay_feature(&self, layer: &str, id: &str) -> Option<&MapOverlayFeature> {
        self.overlays.feature(layer, id)
    }

    /// 🕹️ The selected feature ids of one granularity, in id order.
    pub fn selected_ids<'a>(&'a self, granularity: &str) -> impl Iterator<Item = &'a str> + 'a {
        self.selected.get(granularity).into_iter().flat_map(|ids| ids.iter()).map(String::as_str)
    }

    pub fn hovered_kind(&self) -> Option<&str> {
        self.hovered_kind.as_deref()
    }

    pub fn hovered_id(&self) -> Option<&str> {
        self.hovered_id.as_deref()
    }

    fn push_event(&mut self, kind: &str, payload: serde_json::Value) {
        self.events.push(serde_json::Value::Object(serde_json::Map::from_iter([("type".into(), kind.into()), ("payload".into(), payload)])));
    }
}
// #endregion 🔖️MapContent
// #endregion 🔖️CameraAndPicking
