def edit(p,old,new,count=1):
    s=open(p,encoding='utf-8').read()
    assert s.count(old)==count,(p,old,s.count(old))
    open(p,'w',encoding='utf-8').write(s.replace(old,new))
v='🧭️view-aids/🦀️.rs'
edit(v,'    /// 📐️ The document\'s guides as the host shows them.','''    /// 🖼️ The document canvas, as the last synced document carries it.
    pub(super) fn document_canvas(&self) -> Option<SnapBox> {
        self.view_aids.canvas
    }

    /// 🔲️ Dims what lies outside the document canvas and draws its boundary, in screen pixels.
    pub(super) fn append_canvas_frame(&self, scene: &mut Scene) {
        let Some(canvas) = self.document_canvas() else { return };
        let (left, top) = self.world_to_screen_point(canvas.x, canvas.y);
        let (right, bottom) = self.world_to_screen_point(canvas.x + canvas.width, canvas.y + canvas.height);
        for [x0, y0, x1, y1] in transform_gesture::surround([left, top, right, bottom], [f64::from(self.viewport.width), f64::from(self.viewport.height)]) {
            scene.fill(FillRule::NonZero, Affine::IDENTITY, Color::from_rgba8(0, 0, 0, 120), None, &Rect::new(x0, y0, x1, y1));
        }
        scene.stroke(&Stroke::new(1.0), Affine::IDENTITY, Color::from_rgba8(128, 128, 128, 255), None, &Rect::new(left, top, right, bottom));
    }

    /// 📐️ The document's guides as the host shows them.''')
r='🖥️raster-host/🦀️.rs'
edit(r,'        if !matches!(self.composite.view,compositing::View::Mask(_)){self.append_selection_chrome(','''        let transforming = self.show_selection_chrome && matches!(self.composite.view, compositing::View::Composite);
        if transforming { self.transform_preview(&mut scene); }
        self.append_canvas_frame(&mut scene);
        if !matches!(self.composite.view,compositing::View::Mask(_)){self.append_selection_chrome(''')
edit(r,'if self.show_selection_chrome && matches!(self.composite.view, compositing::View::Composite) { self.transform_overlay(&mut scene); }','if transforming { self.transform_overlay(&mut scene); }')
