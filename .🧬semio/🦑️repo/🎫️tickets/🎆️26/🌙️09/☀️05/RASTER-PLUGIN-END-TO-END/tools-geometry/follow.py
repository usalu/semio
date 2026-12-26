import json
def edit(p,old,new,count=1):
    s=open(p,encoding='utf-8').read()
    assert s.count(old)==count,(p,old,s.count(old))
    open(p,'w',encoding='utf-8').write(s.replace(old,new))
def append(p,text):
    s=open(p,encoding='utf-8').read()
    open(p,'w',encoding='utf-8').write(s+text)

m='🔄️transform-gesture/🦀️.rs'
edit(m,'/// 🧲️ No snapping.','''/// 🔲️ The four rectangles `[x0, y0, x1, y1]` (top, bottom, left, right) that cover a viewport of `size` outside `inner`.
pub fn surround(inner: [f64; 4], size: [f64; 2]) -> [[f64; 4]; 4] {
    let ([left, right], [top, bottom]) = ([inner[0], inner[2]].map(|x| x.clamp(0.0, size[0])), [inner[1], inner[3]].map(|y| y.clamp(0.0, size[1])));
    [[0.0, 0.0, size[0], top], [0.0, bottom, size[0], size[1]], [0.0, top, left, bottom], [right, top, size[0], bottom]]
}

/// 🧲️ No snapping.''')
t='🔄️transform-gesture/🟦️.ts'
append(t,'''
/** 🔲️ The four rectangles `[x0, y0, x1, y1]` (top, bottom, left, right) that cover a viewport of `size` outside `inner`. */
export function surround(inner: readonly [number, number, number, number], size: readonly [number, number]): [number, number, number, number][] {
  const clamp = (value: number, limit: number) => Math.min(Math.max(value, 0), limit);
  const left = clamp(inner[0], size[0]), right = clamp(inner[2], size[0]), top = clamp(inner[1], size[1]), bottom = clamp(inner[3], size[1]);
  return [[0, 0, size[0], top], [0, bottom, size[0], size[1]], [0, top, left, bottom], [right, top, size[0], bottom]];
}
''')
f='🧪️tests/🧫️fixtures/🔄️transform-gesture/🔣️.json'
edit(f,'  "announcements": {','''  "surrounds": [
    { "inner": [20, 10, 60, 40], "size": [100, 80], "rects": [[0, 0, 100, 10], [0, 40, 100, 80], [0, 10, 20, 40], [60, 10, 100, 40]] },
    { "inner": [-30, -10, 60, 200], "size": [100, 80], "rects": [[0, 0, 100, 0], [0, 80, 100, 80], [0, 0, 0, 80], [60, 0, 100, 80]] },
    { "inner": [200, 10, 300, 40], "size": [100, 80], "rects": [[0, 0, 100, 10], [0, 40, 100, 80], [0, 10, 100, 40], [100, 10, 100, 40]] }
  ],
  "announcements": {''')
tt='🔄️transform-gesture/🧪️tests/🟦️.ts'
s=open(tt,encoding='utf-8').read()
i=s.index('} from "../🟦️.ts"'); s=s[:i].rstrip()+', surround '+s[i:]
s=s.replace('  test("announcements", () => {','''  test("surrounds cover exactly what lies outside", () => {
    for (const row of fixture.surrounds) {
      const [left, top, right, bottom] = row.inner as [number, number, number, number], [width, height] = row.size as [number, number];
      const rects = surround([left, top, right, bottom], [width, height]);
      expect(rects).toEqual(row.rects as [number, number, number, number][]);
      const inside = Math.max(0, Math.min(right, width) - Math.max(left, 0)) * Math.max(0, Math.min(bottom, height) - Math.max(top, 0));
      expect(rects.reduce((sum, [x0, y0, x1, y1]) => sum + (x1 - x0) * (y1 - y0), 0)).toBe(width * height - inside);
    }
  });
  test("announcements", () => {''')
open(tt,'w',encoding='utf-8').write(s)
rt='🧪️tests/🔬️unit/🔄️transform-gesture/🦀️.rs'
edit(rt,'    let row = &fixture["announcements"];','''    for row in fixture["surrounds"].as_array().unwrap() {
        let (inner, size) = (numbers::<4>(&row["inner"]), numbers::<2>(&row["size"]));
        let rects = surround(inner, size);
        assert_eq!(rects.map(|rect| rect.to_vec()).to_vec(), row["rects"].as_array().unwrap().iter().map(|rect| numbers::<4>(rect).to_vec()).collect::<Vec<_>>());
        let viewport = kurbo::Rect::new(0.0, 0.0, size[0], size[1]);
        let inside = viewport.intersect(kurbo::Rect::new(inner[0], inner[1], inner[2], inner[3])).area();
        assert_eq!(rects.iter().map(|[x0, y0, x1, y1]| kurbo::Rect::new(*x0, *y0, *x1, *y1).area()).sum::<f64>(), viewport.area() - inside);
    }
    let row = &fixture["announcements"];''')

h='🕹️transform-tool/🦀️.rs'
edit(h,'const CROP: &str = "transformCrop";\n','''const CROP: &str = "transformCrop";
/// 🕳️ The image key of a previewed layer's pixels without the lifted selection.
const REMAINDER: &str = "transform:remainder";
''')
edit(h,'    hidden: Vec<String>,\n','''    hidden: Vec<String>,
    punched: Option<(String, Option<String>)>,
''')
edit(h,'fn inverted(matrix','''fn stack_key<'a>(layers: &'a [RasterStackLayer], id: &str) -> Option<&'a Option<String>> {
    layers.iter().find_map(|layer| match &layer.content {
        RasterStackContent::Pixel { image_key, .. } if layer.id == id => Some(image_key),
        RasterStackContent::Group(children) => stack_key(children, id),
        _ => None,
    })
}

fn set_stack_key(layers: &mut [RasterStackLayer], id: &str, key: Option<String>) {
    for layer in layers {
        match &mut layer.content {
            RasterStackContent::Pixel { image_key, .. } if layer.id == id => *image_key = key.clone(),
            RasterStackContent::Group(children) => set_stack_key(children, id, key.clone()),
            _ => {}
        }
    }
}

fn inverted(matrix''')
edit(h,'''        self.transform_hide(Vec::new());
    }

    fn transform_hide''','''        self.transform_hide(Vec::new());
        self.transform_punch(None);
    }

    /// 🕳️ Composites `wanted` without its selected pixels while their preview moves, and restores any other layer.
    fn transform_punch(&mut self, wanted: Option<&str>) {
        let held = self.transform.punched.as_ref().map(|(id, _)| (id.as_str(), stack_key(&self.document.stack, id).is_some_and(|key| key.as_deref() == Some(REMAINDER))));
        if held.map(|(id, applied)| (Some(id), applied)) == wanted.map(|id| (Some(id), true)) {
            return;
        }
        let mut changed = false;
        if let Some((id, original)) = self.transform.punched.take() {
            if stack_key(&self.document.stack, &id).is_some_and(|key| key.as_deref() == Some(REMAINDER)) {
                set_stack_key(Arc::make_mut(&mut self.document.stack), &id, original);
            }
            self.buffers.paint.remove(REMAINDER);
            changed = true;
        }
        if let Some((id, original)) = wanted.and_then(|id| Some((id, stack_key(&self.document.stack, id)?.clone()))) {
            if let Some(remainder) = self.remainder(id, original.as_deref()) {
                self.buffers.paint.insert(REMAINDER.to_owned(), Arc::new(remainder));
                set_stack_key(Arc::make_mut(&mut self.document.stack), id, Some(REMAINDER.to_owned()));
                self.transform.punched = Some((id.to_owned(), original));
                changed = true;
            }
        }
        if changed {
            self.invalidate_composite();
        }
    }

    fn remainder(&self, id: &str, image_key: Option<&str>) -> Option<semio_framework_pixels::RasterImage> {
        let selection = self.transform.selection.as_ref()?;
        let fallback = RasterHost::layer_pixel_buffer_key(id);
        let image = self.buffers.paint.get(image_key.unwrap_or(&fallback))?;
        if (image.width, image.height) != (selection.width, selection.height) {
            return None;
        }
        let mut remainder = semio_framework_pixels::RasterImage::clone(image);
        for (start, length, coverage) in &selection.spans {
            for alpha in remainder.pixels.iter_mut().skip(start * 4 + 3).step_by(4).take(*length) {
                *alpha = ((u32::from(*alpha) * u32::from(255 - *coverage) + 127) / 255) as u8;
            }
        }
        Some(remainder)
    }

    fn transform_hide''')

s=open(h,encoding='utf-8').read()
a=s.index('    fn canvas_bounds(&self)'); b=s.index('    fn camera_matrix(&self)')
s=s[:a]+'''    fn transform_crop(&mut self) -> Option<CropRect> {
        let canvas = self.document_canvas()?;
        let bounds = CropRect { x: canvas.x, y: canvas.y, width: canvas.width, height: canvas.height };
        if self.transform.crop.as_ref().is_none_or(|(original, _, _)| *original != bounds) {
            self.transform.crop = Some((bounds, bounds, None));
        }
        self.transform.crop.as_ref().map(|crop| crop.1)
    }

'''+s[b:]

a=s.index('    /// 🖼️ Draws the tool\'s preview and handles'); b=s.index('    fn crop_overlay(&self')
s=s[:a]+'''    /// 🖼️ Draws the moved pictures over the composite and takes their sources out of it.
    pub(super) fn transform_preview(&mut self, scene: &mut Scene) {
        let active = (self.active_utility == MOVE || self.active_utility == FREE) && self.transform_session();
        let Some(mut session) = self.transform.session.take().filter(|_| active) else {
            self.transform_hide(Vec::new());
            self.transform_punch(None);
            return;
        };
        let view = self.camera_matrix();
        let moved = !is_identity(&session.state);
        self.transform_hide(if moved { session.subjects.iter().filter(|subject| subject.selection.is_none()).map(|subject| subject.layer_id.clone()).collect() } else { Vec::new() });
        self.transform_punch(session.subjects.iter().find(|subject| moved && subject.selection == Some(TransformTarget::Pixels)).map(|subject| subject.layer_id.as_str()));
        for subject in session.subjects.iter().filter(|_| moved) {
            let box_to_screen = multiply(view, multiply(subject.world, multiply(session.state.delta, subject.frame.placement)));
            let lifted = subject.selection.map(|_| vec![(format!("selection:{}", subject.layer_id), [1.0, 0.0, 0.0, 1.0, subject.frame.x, subject.frame.y])]);
            for (key, placement) in lifted.as_ref().unwrap_or(&subject.images) {
                if !session.pictures.iter().any(|(name, _)| name == key) {
                    if let Some(picture) = self.picture(subject, key) {
                        session.pictures.push((key.clone(), Arc::new(picture)));
                    }
                }
                if let Some((_, picture)) = session.pictures.iter().find(|(name, _)| name == key) {
                    raster::draw_image_arc(scene, picture, Affine::new(multiply(box_to_screen, *placement)));
                }
            }
        }
        self.transform.session = Some(session);
    }

    /// 🖼️ Draws the tool's outlines and handles, in screen pixels.
    pub(super) fn transform_overlay(&mut self, scene: &mut Scene) {
        let view = self.camera_matrix();
        if self.active_utility == CROP {
            if let Some(rect) = self.transform_crop() {
                self.crop_overlay(scene, view, rect);
            }
            return;
        }
        let tool_is_free = self.active_utility == FREE;
        let Some(session) = self.transform.session.as_ref() else { return };
        for subject in &session.subjects {
            let box_to_screen = multiply(view, multiply(subject.world, multiply(session.state.delta, subject.frame.placement)));
            let points = corners(&subject.frame, box_to_screen);
            let mut outline = BezPath::new();
            outline.move_to((points[0][0], points[0][1]));
            for point in &points[1..] {
                outline.line_to((point[0], point[1]));
            }
            outline.close_path();
            scene.stroke(&Stroke::new(1.0), Affine::IDENTITY, chrome(false), None, &outline);
            if tool_is_free {
                for index in 0..8 {
                    let [x, y] = apply(box_to_screen, handle_local(&subject.frame, index));
                    let color = chrome(self.transform.focus == index + 1);
                    scene.fill(FillRule::NonZero, Affine::IDENTITY, color, None, &Rect::new(x - 4.0, y - 4.0, x + 4.0, y + 4.0));
                }
                let [x, y] = apply(box_to_screen, session.state.pivot);
                let color = chrome(self.transform.focus == PIVOT_FOCUS);
                scene.stroke(&Stroke::new(2.0), Affine::IDENTITY, color, None, &Circle::new(Point::new(x, y), 5.0));
            }
        }
    }

'''+s[b:]
open(h,'w',encoding='utf-8').write(s)
edit(h,'''        for shade in [Rect::new(0.0, 0.0, width, top.max(0.0)), Rect::new(0.0, bottom.max(0.0), width, height.max(bottom)), Rect::new(0.0, top, left.max(0.0), bottom), Rect::new(right, top, width.max(right), bottom)] {
            scene.fill(FillRule::NonZero, Affine::IDENTITY, Color::from_rgba8(0, 0, 0, 120), None, &shade);
        }''','''        for [x0, y0, x1, y1] in surround([left, top, right, bottom], [width, height]) {
            scene.fill(FillRule::NonZero, Affine::IDENTITY, Color::from_rgba8(0, 0, 0, 120), None, &Rect::new(x0, y0, x1, y1));
        }''')
