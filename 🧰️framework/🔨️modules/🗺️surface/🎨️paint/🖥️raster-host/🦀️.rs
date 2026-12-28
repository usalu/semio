//! 🖥️ Raster host of surface paint: the layer buffers, the raster host record and its compositing, painting and document operations. See [`super`].

use super::*;

// #region 🔖️Host
#[derive(Default)]
pub(super) struct RasterLayerBuffers {
    pub(super) paint: HashMap<String, Arc<semio_framework_pixels::RasterImage>>,
}

pub struct RasterHost {
    /// 🖱️ (c) Preview/Effect — live viewport camera during pan/zoom, never dispatched at frame rate.
    /// Mirrors `RasterConfig.camera` (`RasterConfigMutation` LOCAL_UI, plugin-owned) once a gesture settles.
    #[doc(hidden)]
    pub camera: Camera,
    /// 🖥️ (d) Render-session wiring — device viewport size/DPR, not document content.
    #[doc(hidden)]
    pub viewport: Viewport,
    /// 🎞️ (a) elsewhere, not here — wholesale mirror of the plugin's real `RasterSnapshot.layers`
    /// (`crate::artifacts::raster::schema::snapshot`), refreshed by [`RasterHost::sync_document_json`].
    /// The 11 real `create/delete/rename/move/resize/reorder-layers` + `change-layer-*` +
    /// `add/remove-layer-asset` triads already live on that owner; authoring a second mutation set
    /// here would duplicate authoritative state, the exact violation this ticket exists to remove.
    pub(super) document: RasterDocument,
    /// 🖌️ (d) ephemeral working representation during an active paint gesture — raw pixel scratch
    /// buffers keyed by layer: drop at any instant and nothing a user has committed is lost. The eventual persisted commit of
    /// painted pixels is an `image:in`-shaped asset import through the plugin's real `add-layer-asset`
    /// mutation (see the module docstring) — this host never calls that; it only holds the scratch.
    pub(super) buffers: RasterLayerBuffers,
    pub(super) composite: compositing::RetainedComposite,
    /// 📥️ (d) runtime wiring — PNG uploads still being decoded in frame slices.
    pub(super) uploads: image_upload::UploadQueue,
    #[doc(hidden)]
    pub upload_error: Option<String>,
    /// 🔁️ (d) runtime wiring — the last document JSON parsed, so an identical sync skips the reparse.
    pub(super) document_json: Option<String>,
    /// 🧰️ (c) Preview/Effect — active tool id. Mirrors `RasterConfig.active_utility_id`
    /// (`RasterConfigMutation::SetActiveUtility`, plugin-owned LOCAL_UI state).
    pub(super) active_utility: String,
    /// 🖌️ (c) Preview/Effect — brush diameter. Mirrors `RasterConfig.brush_size`
    /// (`RasterConfigMutation::SetBrushSize`, plugin-owned LOCAL_UI state).
    pub(super) brush_size: f32,
    /// 🖌️ (c) Preview/Effect — brush opacity. Mirrors `RasterConfig.brush_opacity`, plugin-owned.
    pub(super) brush_opacity: f32,
    /// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM W3c: (c) Preview/Effect — hover
    /// feedback id, read from the framework's `DomainHover` via [`RasterHost::sync_interaction`], not
    /// pushed by the app anymore.
    pub(super) hovered_id: Option<String>,
    /// 🕹️ (c) Preview/Effect — selection ids, read from the framework's `DomainSelection` via
    /// [`RasterHost::sync_interaction`].
    pub(super) selected_ids: Vec<String>,
    pub(super) paint_gesture: Option<gesture::PaintGesture>,
    /// ⏳️ (c) Preview/Effect — the released strokes the pictures do not contain yet, and what each buffer shows of them.
    pub(super) held: gesture::settling::HeldStrokes,
    pub(super) paint_edit: Option<PaintEditCommand>,
    pub(super) keyboard: PixelKeyboard,
    /// 🖌️ (c) Preview/Effect — gradient and retouch settings and the host-local clone and heal source point.
    pub(super) pixel_tools: pixel_tools::PixelToolState,
    /// 🕹️ (c) Preview/Effect — the move, free transform and crop gesture in flight.
    pub(super) transform: transform_tool::TransformTool,
    /// 🖐️ (c) Preview/Effect — pan-gesture-in-progress flag, discarded on release.
    pub(super) panning: bool,
    pub(super) brush_color: [u8; 4],
    pub(super) brush_hardness: f32,
    pub(super) paint_target: PaintTarget,
    pub(super) mask_value: u8,
    /// 💧️ (a) Session setting: the eyedropper reads the composite instead of the selected layer.
    pub(super) eyedropper_sample_all: bool,
    /// 💧️ (a) Session setting: the edge length of the eyedropper window in pixels.
    pub(super) eyedropper_sample_size: u32,
    pub(super) pointer_pressure: u8,
    pub(super) navigation: navigation_tool::NavigationTool,
    /// 🖐️ (c) Preview/Effect — pan interpolation anchor, discarded on release.
    pub(super) pan_last: Option<Point>,
    /// 👁️ (c) Preview/Effect — selection-chrome visibility toggle, UI rendering only.
    pub(super) show_selection_chrome: bool,
    /// 🎨️ (d) runtime wiring — clear color derived from the app's UI theme, recomputed on theme change.
    pub(super) theme_clear: Color,
    /// 🎨️ (d) runtime wiring — checkerboard fill cache derived from `theme_clear`.
    pub(super) checkerboard_light_cell: u8,
    /// 🎨️ (d) runtime wiring — checkerboard fill cache derived from `theme_clear`.
    pub(super) checkerboard_dark_cell: u8,
    /// 🧭️ (c) Preview/Effect — rulers, grid, guides and snapping, see [`ViewAidState`].
    pub(super) view_aids: ViewAidState,
    /// 🔤️ (c) Preview/Effect — the text and shape gesture in flight, see [`content_tool`].
    pub(super) content: content_tool::ContentToolState,
}

impl Default for RasterHost {
    fn default() -> Self {
        Self::new()
    }
}

impl RasterHost {
    /// 🧮️ Advances queued uploads first, then the composite; a call performs at most one frame of steps (one pixel of one compositing command each), whatever the grant.
    pub fn advance_composite(&mut self,budget:usize)->Result<semio_framework_pixels::editing::PixelProgress,String>{
        if self.uploads.is_empty(){return self.advance_retained(budget);}
        let progress=self.advance_uploads(budget)?;
        Ok(semio_framework_pixels::editing::PixelProgress {done:progress.done&&!self.composite.pending,..progress})
    }
    /// 🔭️ Advances the retained composite with the tiles in view first.
    pub(super) fn advance_retained(&mut self,budget:usize)->Result<semio_framework_pixels::editing::PixelProgress,String>{
        let (a,b)=(self.screen_to_world(0.0,0.0),self.screen_to_world(f64::from(self.viewport.width),f64::from(self.viewport.height)));
        self.composite.priority=Some([a.x.min(b.x),a.y.min(b.y),a.x.max(b.x),a.y.max(b.y)]);
        self.composite.styles=Arc::clone(&self.document.styles);
        self.composite.advance(budget,&self.document.stack,&self.buffers.paint)
    }
    pub fn composite_pixels(&self)->Option<CompositePixels<'_>>{self.composite.output.as_ref().map(|output|CompositePixels {width:output.width,height:output.height,pixels:&output.pixels})}
    pub fn composite_pending(&self)->bool{self.composite.pending||!self.uploads.is_empty()}
    /// 🖼️ Changes only when the retained composite publishes a visible picture or geometry.
    pub fn composite_visible_generation(&self)->u64{self.composite.visible_generation()}
    /// 🖌️ Held or live stroke overlays may change independently of the composite picture.
    pub fn composite_overlay_active(&self)->bool{self.paint_gesture.is_some()||!self.held.is_empty()}
    pub fn cancel_composite(&mut self){self.composite.cancel();}
    pub fn composite_progress_json(&self)->String{self.composite.progress_json()}
    pub fn set_composite_view(&mut self,mode:&str,id:Option<&str>){self.composite.select(match (mode,id){("layer",Some(id))=>compositing::View::Layer(id.into()),("mask",Some(id))=>compositing::View::Mask(id.into()),_=>compositing::View::Composite});}

    pub fn new() -> Self {
        let theme_clear = theme::canvas_clear_for(ui_styling::appearance::AppearanceName::Light);
        let (checkerboard_light_cell, checkerboard_dark_cell) = theme::checkerboard_shades_for_clear(theme_clear);
        Self {
            camera: Camera { x: 0.0, y: 0.0, zoom: 1.0 },
            viewport: Viewport { width: 800, height: 600, dpr: 1.0 },
            document: RasterDocument { layers: vec![],stack:Arc::default(),styles:Arc::default() },
            buffers: RasterLayerBuffers::default(),
            composite: compositing::RetainedComposite::default(),
            uploads: image_upload::UploadQueue::default(),
            upload_error: None,
            document_json: None,
            active_utility: "selectMarquee".into(),
            brush_size: 24.0,
            brush_opacity: 1.0,
            hovered_id: None,
            selected_ids: vec![],
            panning: false,
            brush_color: [40, 120, 220, 255],
            brush_hardness: 1.0,
            paint_target: PaintTarget::Pixels,
            mask_value: 255,
            eyedropper_sample_all: false,
            eyedropper_sample_size: 1,
            pointer_pressure: 255,
            navigation: Default::default(),
            paint_gesture: None,
            held: Default::default(),
            paint_edit: None,
            keyboard: PixelKeyboard::default(),
            pixel_tools: Default::default(),
            transform: Default::default(),
            pan_last: None,
            show_selection_chrome: true,
            theme_clear,
            checkerboard_light_cell,
            checkerboard_dark_cell,
            view_aids: ViewAidState::default(),
            content: Default::default(),
        }
    }

    /// 👻️ World coordinates to surface-local pixels through the raster canvas's live camera.
    pub fn world_to_screen_point(&self, wx: f64, wy: f64) -> (f64, f64) {
        let point = camera::world_to_screen(&self.camera, &self.viewport, Point::new(wx, wy));
        (point.x, point.y)
    }

    pub fn set_canvas_theme_from_json(&mut self, json: &str) -> Result<(), FrameworkSurfacePaintError> {
        let v: serde_json::Value = serde_json::from_str(json)?;
        theme::merge_color_field(&mut self.theme_clear, &v, "rasterClear");
        let (checkerboard_light_cell, checkerboard_dark_cell) = theme::checkerboard_shades_for_clear(self.theme_clear);
        self.checkerboard_light_cell = checkerboard_light_cell;
        self.checkerboard_dark_cell = checkerboard_dark_cell;
        Ok(())
    }

    pub fn set_size(&mut self, width: u32, height: u32, dpr: f64) {
        self.viewport.width = width.max(1);
        self.viewport.height = height.max(1);
        self.viewport.dpr = dpr.max(1.0);
    }

    pub fn set_show_selection_chrome(&mut self, enabled: bool) {
        self.show_selection_chrome = enabled;
    }

    pub fn set_camera(&mut self, x: f64, y: f64, zoom: f64) {
        self.camera.x = x;
        self.camera.y = y;
        self.camera.zoom = camera::clamp_zoom(zoom);
    }

    pub fn wheel_screen(&mut self, sx: f64, sy: f64, delta_y: f64) {
        camera::wheel_screen(&mut self.camera, &self.viewport, sx, sy, delta_y);
    }

    pub(super) fn screen_to_world(&self, sx: f64, sy: f64) -> Point {
        camera::screen_to_world(&self.camera, &self.viewport, Point::new(sx, sy))
    }

    pub fn pointer_down_screen(&mut self, sx: f64, sy: f64, button: u8) {
        if button == 1 || (button == 0 && self.active_utility == "panCanvas") {
            self.panning = true;
            self.pan_last = Some(Point::new(sx, sy));
            return;
        }
        if button == 0 && self.paint_edit.is_none() {
            match self.active_utility.as_str() {
                "paintBrush" | "paintPencil" | "paintEraser" | "paintGradient" | "retouchClone" | "retouchHeal" | "retouchSmudge" | "retouchDodge" | "retouchBurn" => {
                    let world = self.screen_to_world(sx, sy);
                    let alt = self.pointer_alt();
                    self.paint_tool_down(world, alt);
                }
                "paintBucket" => self.paint_edit = gesture::PaintGesture::click(self, self.screen_to_world(sx, sy), "bucket"),
                "paintMagicEraser" => self.paint_edit = gesture::PaintGesture::click(self, self.screen_to_world(sx, sy), "magicEraser"),
                "transformMove" => {
                    self.auto_pick_pointer_down(sx, sy);
                    self.transform_pointer_down(sx, sy);
                }
                "transformFree" | "transformCrop" => self.transform_pointer_down(sx, sy),
                "zoomCanvas" => self.zoom_pointer_down(sx, sy),
                "addText" | "addShape" => self.content_pointer_down(sx, sy),
                _ => {}
            }
        }
    }

    pub fn pointer_move_screen(&mut self, sx: f64, sy: f64) {
        if self.panning {
            if let Some(last) = self.pan_last {
                let dx = (sx - last.x) / self.camera.zoom;
                let dy = (sy - last.y) / self.camera.zoom;
                self.camera.x -= dx;
                self.camera.y -= dy;
            }
            self.pan_last = Some(Point::new(sx, sy));
            return;
        }
        self.transform_pointer_move(sx, sy);
        self.content_pointer_move(sx, sy);
        self.zoom_pointer_move(sx, sy);
        let world = self.screen_to_world(sx, sy);
        self.hover_stroke(world);
        if let Some(gesture) = self.paint_gesture.as_mut() {
            if self.paint_edit.is_none() { self.paint_edit = gesture.rollover(); }
            gesture.push(world, self.pointer_pressure);
            if self.paint_edit.is_none() { self.paint_edit = gesture.stream(); }
        }
        if self.paint_gesture.as_ref().is_some_and(|gesture| gesture.full) { self.release_paint_gesture(); }
    }

    pub fn pointer_up_screen(&mut self, sx: f64, sy: f64) {
        if !self.panning { self.transform_pointer_up(sx, sy); self.content_pointer_up(sx, sy); self.zoom_pointer_up(sx, sy); }
        self.panning = false;
        self.pan_last = None;
        let world = self.screen_to_world(sx, sy);
        if let Some(gesture) = self.paint_gesture.as_mut() {
            let pressure = gesture.pressures.last().copied().unwrap_or(255);
            gesture.push(world, pressure);
            self.release_paint_gesture();
        }
    }

    /// 🏁️ Ends the gesture in flight as its edit and holds its preview until the picture shows the result.
    pub(super) fn release_paint_gesture(&mut self) {
        let Some(mut gesture) = self.paint_gesture.take() else { return };
        let finished = gesture.finish();
        if let (Some(_), Some(&end)) = (finished.as_ref(), gesture.points.last()) {
            self.remember_stroke_end(&gesture.command.layer_id, gesture.command.tool, end);
        }
        if finished.is_some() { self.settle(gesture); } else { self.restore_retouch_preview(gesture.retouch.as_ref()); }
        self.paint_edit = match (self.paint_edit.take(), finished) {
            (Some(pending), Some(mut release)) if pending.phase == Some("stream") && pending.press == release.press => {
                release.points.splice(0..0, pending.points);
                release.pressures.splice(0..0, pending.pressures);
                Some(release)
            }
            (pending, release) => release.or(pending),
        };
    }

    pub fn pointer_cancel_screen(&mut self) {
        self.panning = false;
        self.pan_last = None;
        self.abandon_paint_gesture();
        self.transform_pointer_cancel();
        self.content_cancel();
        self.zoom_cancel();
    }

    /// 🧯️ Drops the gesture in flight; one that already streamed leaves the abort of its press to publish.
    fn abandon_paint_gesture(&mut self) {
        let Some(gesture) = self.paint_gesture.take() else { return };
        self.restore_retouch_preview(gesture.retouch.as_ref());
        if let Some(abort) = gesture.abandon() {
            self.paint_edit.get_or_insert(abort);
        }
    }

    pub fn paint_edit(&self) -> Option<&PaintEditCommand> { self.paint_edit.as_ref() }
    pub fn take_paint_edit(&mut self) -> Option<PaintEditCommand> {
        let edit = self.paint_edit.take();
        if let Some(edit) = &edit { self.press_dispatched(edit); }
        edit
    }
    pub fn set_paint_target(&mut self,target:PaintTarget){if self.paint_target!=target{self.paint_target=target;self.invalidate_paint_gesture();}}
    pub fn set_mask_value(&mut self,value:u8){self.mask_value=value;}
    /// 🖊️ The pen pressure of the pointer event about to be handled; `None` for every pointer without one.
    pub fn set_pointer_pressure(&mut self, pressure: Option<f32>) { self.pointer_pressure = pressure.map_or(255, |value| (f64::from(value).clamp(0.0, 1.0) * 255.0).round() as u8); }
    pub fn set_eyedropper(&mut self,sample_all:bool,size:u32){self.eyedropper_sample_all=sample_all;self.eyedropper_sample_size=size;}
    pub fn set_brush_color(&mut self, color: [u8; 4]) { self.brush_color = color; }
    pub fn set_brush_hardness(&mut self, hardness: f32) { self.brush_hardness = hardness.clamp(0.0, 1.0); }

    pub(super) fn layer_pixel_buffer_key(id: &str) -> String { semio_framework_surface_paint_model::layer_pixel_buffer_key(id) }

    pub fn sync_document_json(&mut self, json: &str) -> Result<(), FrameworkSurfacePaintError> {
        if self.document_json.as_deref()==Some(json){return Ok(());}
        self.document = parse_document(json)?;
        self.view_aids.sync_document(json);
        self.content_sync_document(json);
        self.document_json = Some(json.to_owned());
        self.refresh_image_extents();
        self.invalidate_paint_gesture();
        self.invalidate_composite();
        self.publish_presses(json);
        Ok(())
    }

    pub(super) fn invalidate_composite(&mut self){self.composite.styles=Arc::clone(&self.document.styles);self.composite.invalidate(&self.document.stack,&self.buffers.paint);}

    pub(super) fn invalidate_paint_gesture(&mut self){
        if self.paint_gesture.as_ref().is_some_and(|gesture|!gesture.matches(self)){self.abandon_paint_gesture();}
    }

    pub(super) fn refresh_image_extents(&mut self){
        fn visit(nodes:&mut [LayerNode],stack:&[RasterStackLayer],images:&HashMap<String,Arc<semio_framework_pixels::RasterImage>>){
            for (node,layer) in nodes.iter_mut().zip(stack){match (node,&layer.content){
                (LayerNode::Pixel {id,width,height,..},RasterStackContent::Pixel {width:display_width,height:display_height,image_key})=>{
                    let fallback=RasterHost::layer_pixel_buffer_key(id);let image=images.get(image_key.as_deref().unwrap_or(&fallback));
                    *width=display_width.unwrap_or_else(||image.map_or(512,|image|image.width));*height=display_height.unwrap_or_else(||image.map_or(512,|image|image.height));
                }
                (LayerNode::Group {children,..},RasterStackContent::Group(stack))=>visit(children,stack,images),
                _=>{}
            }}
        }
        visit(&mut self.document.layers,&self.document.stack,&self.buffers.paint);
    }

    pub fn set_active_utility(&mut self, utility: &str) {
        if self.active_utility!=utility {self.abandon_paint_gesture();self.transform_reset();self.content_reset();self.zoom_cancel();}
        self.active_utility = utility.to_string();
    }

    pub fn set_brush_size(&mut self, size: f32) {
        self.brush_size = size;
    }

    pub fn set_brush_opacity(&mut self, opacity: f32) {
        self.brush_opacity = opacity.clamp(0.0, 1.0);
    }

    /// 🕹️ Replaces the deleted `set_hovered_id`/`set_selection_ids_json` push-setters — reads the
    /// framework's current `DomainSelection.ids`/`DomainHover.ids.first()` for this domain, called at
    /// render time instead of pushed arbitrarily by app code.
    pub fn sync_interaction(&mut self, selected_ids: &[String], hovered_id: Option<&str>) {
        self.selected_ids = self.resolved_selection(selected_ids);
        self.invalidate_paint_gesture();
        self.hovered_id = hovered_id.map(str::to_string);
    }

    /// 🔍️ Whether [`RasterHost::sync_interaction`] with these arguments would leave the selection and hover as they are.
    pub fn interaction_matches(&self, selected_ids: &[String], hovered_id: Option<&str>) -> bool {
        self.selected_ids == selected_ids && self.hovered_id.as_deref() == hovered_id
    }

    pub fn camera_json(&self) -> String {
        serde_json::json!({ "x": self.camera.x, "y": self.camera.y, "zoom": self.camera.zoom }).to_string()
    }

    fn append_selection_chrome(&self,scene:&mut Scene,parent:Affine,layers:&[LayerNode]) {
        for layer in layers {
            match layer {
                LayerNode::Pixel {id,visible,transform,width,height,..} if *visible=>{
                    if self.show_selection_chrome&&(self.hovered_id.as_deref()==Some(id.as_str())||self.selected_ids.iter().any(|selected|selected==id)) {
                        let world=parent*(*transform)*Affine::IDENTITY.translate(Vec2::new(-f64::from(*width)/2.0,-f64::from(*height)/2.0));
                        scene.stroke(&Stroke::new(2.0/self.camera.zoom.max(0.1)),world,Color::from_rgba8(80,160,255,220),None,&Rect::new(0.0,0.0,f64::from(*width),f64::from(*height)));
                    }
                }
                LayerNode::Group {visible,transform,children,..} if *visible=>self.append_selection_chrome(scene,parent*(*transform),children),
                _=>{}
            }
        }
    }

    pub fn build_vector_scene(&mut self) -> Scene {
        self.build_scene_for_layer(None)
    }

    pub fn build_layer_scene(&mut self, layer_id: &str) -> Scene {
        self.build_scene_for_layer(Some(layer_id))
    }

    pub fn build_mask_scene(&mut self,layer_id:&str)->Scene {
        self.set_composite_view("mask",Some(layer_id));self.build_current_scene()
    }

    fn build_scene_for_layer(&mut self,isolated:Option<&str>)->Scene {
        self.set_composite_view(if isolated.is_some(){"layer"}else{"composite"},isolated);self.build_current_scene()
    }

    pub fn build_current_scene(&mut self)->Scene {
        if !self.composite.pending {
            if let Some(buffer)=self.paint_gesture.as_mut().and_then(|gesture|gesture.retouch.as_mut()).and_then(gesture::retouch_preview::RetouchPreview::take_shown){self.show_preview_buffer(buffer);}
        }
        self.advance_scene_work();
        self.advance_held();
        let mut scene=Scene::new();
        let cam=camera::camera_content_affine(&self.camera,&self.viewport);
        if let (Some(output),Some(image))=(&self.composite.output,&self.composite.image) {
            let world=cam*Affine::IDENTITY.translate(Vec2::new(output.origin[0],output.origin[1]));
            if matches!(self.composite.view,compositing::View::Mask(_)) {
                scene.fill(FillRule::NonZero,world,Color::from_rgba8(0,0,0,255),None,&Rect::new(0.0,0.0,f64::from(output.width),f64::from(output.height)));
            }
            scene.draw_retained_image(image.as_ref().clone(),world);
        }
        let transforming = self.show_selection_chrome && matches!(self.composite.view, compositing::View::Composite);
        if transforming { self.transform_preview(&mut scene); }
        self.append_canvas_frame(&mut scene);
        if !matches!(self.composite.view,compositing::View::Mask(_)){self.append_selection_chrome(&mut scene,cam,&self.document.layers);}
        self.sync_keyboard();
        let isolated=match &self.composite.view{compositing::View::Layer(id)|compositing::View::Mask(id)=>Some(id.as_str()),compositing::View::Composite=>None};
        self.held.draw(&self.document.layers, &mut scene, cam, isolated);
        let tint = self.paint_gesture.as_ref().filter(|gesture| gesture.live.is_none()).and_then(|gesture| self.stroke_preview_color(gesture.command.tool));
        if let Some(gesture) = &mut self.paint_gesture {
            if isolated.is_none_or(|id| id == gesture.command.layer_id) {
                let world = cam * gesture.world;
                if let Some(live) = gesture.live.as_mut() {
                    for (origin, image) in live.images() {
                        raster::draw_image_arc(&mut scene, image, world * Affine::IDENTITY.translate(Vec2::new(origin[0], origin[1])));
                    }
                } else if let (Some(color), Some(point)) = (tint, gesture.points.first()) {
                    let mut path = BezPath::new();
                    path.move_to((point[0], point[1]));
                    for point in &gesture.points[1..] { path.line_to((point[0], point[1])); }
                    scene.stroke(&Stroke::new(f64::from(self.brush_size)), world, color, None, &path);
                    scene.fill(FillRule::NonZero, world, color, None, &Circle::new(Point::new(point[0], point[1]), f64::from(self.brush_size) * 0.5));
                }
            }
        }
        if let Some((placement, marquee, cursor)) = self.keyboard_overlay() {
            let world = cam * placement;
            let zoom = self.camera.zoom.max(f64::EPSILON);
            if let Some(marquee) = marquee.filter(|_| self.active_utility != "paintGradient") {
                let (x, y) = (f64::from(marquee.x), f64::from(marquee.y));
                let visible = visible_local_rect(world, f64::from(self.viewport.width), f64::from(self.viewport.height), 8.0 / zoom);
                let path = dashed_rect_path(x, y, f64::from(marquee.width), f64::from(marquee.height), 4.0 / zoom, visible);
                scene.stroke(&Stroke::new(1.0 / zoom), world, Color::from_rgba8(255, 255, 255, 255), None, &path);
            }
            scene.stroke(&Stroke::new(2.0 / zoom), world, Color::from_rgba8(255, 204, 0, 255), None, &Rect::new(f64::from(cursor.x), f64::from(cursor.y), f64::from(cursor.x + 1), f64::from(cursor.y + 1)));
        }
        if isolated.is_none_or(|id| self.selected_ids.first().is_some_and(|selected| selected == id)) { self.append_tool_overlay(&mut scene, cam); }
        let whole = isolated.is_none();
        if transforming { self.transform_overlay(&mut scene); }
        self.zoom_overlay(&mut scene);
        if whole { self.append_content_preview(&mut scene, cam); }
        self.append_view_aids(&mut scene);
        scene
    }

    pub fn build_render_scene(&mut self) -> Scene {
        let inner = self.build_vector_scene();
        render::scale_scene_for_device_pixel_ratio(inner, self.viewport.dpr)
    }
}

/// 🧮️ The most dashes one marquee outline holds, however far in the camera sits.
pub(super) const MARQUEE_DASH_LIMIT: usize = 1 << 14;

/// 🔭️ The viewport rectangle in the local space of `world`, widened by `pad`; unbounded when `world` cannot be inverted.
fn visible_local_rect(world: Affine, width: f64, height: f64, pad: f64) -> Rect {
    let [a, b, c, d, e, f] = world.as_coeffs();
    let determinant = a * d - b * c;
    if !determinant.is_finite() || determinant.abs() <= f64::EPSILON { return Rect::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::INFINITY); }
    let local = [(0.0, 0.0), (width, 0.0), (width, height), (0.0, height)].map(|(sx, sy)| ((d * (sx - e) - c * (sy - f)) / determinant, (a * (sy - f) - b * (sx - e)) / determinant));
    let fold = |pick: fn(&(f64, f64)) -> f64| local.iter().map(pick).fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(value), high.max(value)));
    let ((x0, x1), (y0, y1)) = (fold(|p| p.0), fold(|p| p.1));
    Rect::new(x0 - pad, y0 - pad, x1 + pad, y1 + pad)
}

fn clipped_span(from: f64, to: f64, low: f64, high: f64) -> Option<(f64, f64)> {
    let (start, end) = (from.min(to).max(low), from.max(to).min(high));
    (start <= end).then(|| if to >= from { (start - from, end - from) } else { (from - end, from - start) })
}

/// ┄ The outline of a rectangle as alternating `dash` long drawn and skipped runs, the dashed marquee `setLineDash([4/zoom,4/zoom])` draws in `Paint2dHost`.
/// Only the runs inside `visible` are emitted, at the phase of the full outline, and never more than [`MARQUEE_DASH_LIMIT`], so the count follows the screen and not the zoom.
pub(super) fn dashed_rect_path(x: f64, y: f64, width: f64, height: f64, dash: f64, visible: Rect) -> BezPath {
    let corners = [(x, y), (x + width, y), (x + width, y + height), (x, y + height), (x, y)];
    let mut path = BezPath::new();
    let (mut before, mut steps) = (0.0, 0);
    if !(dash > 0.0) { return path; }
    for edge in corners.windows(2) {
        let ((x0, y0), (x1, y1)) = (edge[0], edge[1]);
        let length = (x1 - x0).hypot(y1 - y0);
        let span = if length == 0.0 { None } else if y0 == y1 {
            (visible.y0()..=visible.y1()).contains(&y0).then(|| clipped_span(x0, x1, visible.x0(), visible.x1())).flatten()
        } else {
            (visible.x0()..=visible.x1()).contains(&x0).then(|| clipped_span(y0, y1, visible.y0(), visible.y1())).flatten()
        };
        if let Some((from, to)) = span {
            let mut index = ((before + from) / dash).floor();
            while index * dash < before + to && steps < 2 * MARQUEE_DASH_LIMIT {
                steps += 1;
                if index.rem_euclid(2.0) == 0.0 {
                    let (start, end) = ((index * dash).max(before + from) - before, ((index + 1.0) * dash).min(before + to) - before);
                    if end > start {
                        let (from, to) = (start / length, end / length);
                        path.move_to((x0 + (x1 - x0) * from, y0 + (y1 - y0) * from));
                        path.line_to((x0 + (x1 - x0) * to, y0 + (y1 - y0) * to));
                    }
                }
                index += 1.0;
            }
        }
        before += length;
    }
    path
}

/// 🖼️ The pixels of a finished composite, borrowed from the host.
#[derive(Clone, Copy, Debug)]
pub struct CompositePixels<'a> {
    pub width: u32,
    pub height: u32,
    pub pixels: &'a [u8],
}

impl canvas_content::CanvasContent for RasterHost {
    fn build_scene(&self) -> Scene {
        Scene::new()
    }

    fn clear_color(&self) -> Color {
        self.theme_clear
    }
}
// #endregion 🔖️Host
