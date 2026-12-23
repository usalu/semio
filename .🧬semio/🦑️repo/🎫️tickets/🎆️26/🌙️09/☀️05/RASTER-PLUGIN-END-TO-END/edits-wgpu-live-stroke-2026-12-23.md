# wgpu host: live stroke preview, prepared edits (not applied, never compiled)

**Second round, read first.** Sections 1 and 3 to 6 still apply to brush, eraser and pencil. For clone, heal, dodge, burn and smudge, sections 9 to 12 replace the overlay: the previewed pixels go into the layer's own buffer and the compositor draws them. Drop `LiveInk::Source`, `LiveStroke::retouch`, `stamp` and the retouch arms of section 5.

Same design as the React host (`✍️editing/🖌️live-stroke`): keep the strongest coverage per pixel, add only the new segment or stamps. Today `build_current_scene` strokes the whole `BezPath` every frame (`🗺️surface/🎨️paint/🖥️raster-host/🦀️.rs`, the `paint_gesture` block).

Difference from React: vello uploads an image by identity, so the buffer is split into 256 × 256 tiles. Only changed tiles get a new `Arc`; memory follows the stroke's area.

Paths: `P` = `🧰️framework/🔨️modules/🔲️pixels`, `S` = `🧰️framework/🔨️modules/🗺️surface/🎨️paint`.

## 1. `P/✍️editing/🦀️.rs`: publish the brush law

Replace `fn stroke_segment_coverage(` with:

```rust
/// 🖊️ The coverage `0..=1` segment `index` of `points` (from the sample before it) lays at the centre of pixel `x`, `y`.
pub fn stroke_segment_coverage(
```

## 2. `P/🎛️adjust/🖌️retouch/🦀️.rs`: incremental stamps

Make `type Dab`, `dab_box` and `dab_coverage` `pub`. Replace the walk inside `stroke_dabs` (from `let spacing` to `Ok(dabs)`) with:

```rust
    let mut trail = DabTrail::new(stroke.size);
    let mut dabs = Vec::new();
    for point in &stroke.points {
        trail.extend(point.map(i64::from), &mut dabs)?;
    }
    Ok(dabs)
}

/// 🐾️ The stamp walk one point at a time: the stamps of a longer stroke start with those of every prefix.
#[derive(Clone, Debug)]
pub struct DabTrail {
    spacing: i64,
    carry: i64,
    last: Option<Dab>,
}

impl DabTrail {
    pub fn new(size: u32) -> Self {
        Self { spacing: i64::from(size / 8).max(16), carry: 0, last: None }
    }

    pub fn extend(&mut self, to: Dab, dabs: &mut Vec<Dab>) -> Result<(), AdjustError> {
        let Some(from) = self.last.replace(to) else {
            dabs.push(to);
            return Ok(());
        };
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let length = root(dx * dx + dy * dy);
        let mut position = self.spacing - self.carry;
        while position <= length {
            if dabs.len() >= MAXIMUM_DABS {
                return Err(AdjustError::Parameter("The stroke is too long for its brush size"));
            }
            dabs.push([from[0] + round_div(dx * position, length), from[1] + round_div(dy * position, length)]);
            position += self.spacing;
        }
        self.carry = length - (position - self.spacing);
        Ok(())
    }
}
```

Export `DabTrail`, `dab_box`, `dab_coverage` from the crate root beside `stroke_dabs`.

## 3. New `S/✍️gesture/🖌️live-stroke/🦀️.rs`

```rust
//! 🖌️ The stroke in flight as layer pixels in tiles: every pixel keeps the strongest coverage any segment or stamp has
//! laid on it, by the final kernels' own rules, so a new sample costs its own segment and never the path before it.
use semio_framework_pixels::{stroke_segment_coverage, RasterImage};
use semio_framework_pixels_adjust::{dab_box, dab_coverage, DabTrail};
use std::{collections::BTreeMap, sync::Arc};

pub const LIVE_TILE: u32 = 256;

#[derive(Clone, Debug)]
pub enum LiveInk {
    Color([u8; 3]),
    Checker,
    Source { image: Arc<RasterImage>, offset: [i32; 2] },
}

struct Tile {
    coverage: Vec<u8>,
    pixels: Vec<u8>,
    image: Option<Arc<RasterImage>>,
}

pub struct LiveStroke {
    extent: (u32, u32),
    size: f64,
    hardness: f64,
    opacity: f64,
    retouch: bool,
    ink: LiveInk,
    last: Option<[f64; 2]>,
    trail: DabTrail,
    size16: u32,
    tiles: BTreeMap<(u32, u32), Tile>,
}

impl LiveStroke {
    pub fn new(extent: (u32, u32), size: f64, hardness: f64, opacity: f64, retouch: bool, ink: LiveInk) -> Self {
        let size16 = (size * 16.0).round().clamp(16.0, 16384.0) as u32;
        Self { extent, size, hardness, opacity, retouch, ink, last: None, trail: DabTrail::new(size16), size16, tiles: BTreeMap::new() }
    }

    pub fn extend(&mut self, point: [f64; 2]) {
        if self.retouch {
            let mut dabs = Vec::new();
            if self.trail.extend([(point[0] * 16.0).round() as i64, (point[1] * 16.0).round() as i64], &mut dabs).is_err() {
                return;
            }
            for dab in dabs {
                self.stamp(dab);
            }
        } else {
            self.segment(point);
        }
    }

    fn segment(&mut self, point: [f64; 2]) {
        let from = self.last.replace(point).unwrap_or(point);
        let (pair, reach) = ([from, point], self.size / 2.0);
        let (width, height) = self.extent;
        let left = (from[0].min(point[0]) - reach).floor().max(0.0);
        let right = (from[0].max(point[0]) + reach).ceil().min(f64::from(width) - 1.0);
        let top = (from[1].min(point[1]) - reach).floor().max(0.0);
        let bottom = (from[1].max(point[1]) + reach).ceil().min(f64::from(height) - 1.0);
        if left > right || top > bottom {
            return;
        }
        for y in top as u32..=bottom as u32 {
            for x in left as u32..=right as u32 {
                let coverage = (stroke_segment_coverage(&pair, self.size, self.hardness, x, y, 1) * 255.0).round() as u8;
                self.cover(x, y, coverage);
            }
        }
    }

    fn stamp(&mut self, dab: [i64; 2]) {
        let hardness = (self.hardness * 255.0).round() as u8;
        let Some(area) = dab_box(dab, self.size16, self.extent.0, self.extent.1) else { return };
        for y in area.y..area.y + area.height {
            for x in area.x..area.x + area.width {
                self.cover(x, y, dab_coverage(dab, self.size16, hardness, x, y) as u8);
            }
        }
    }

    fn cover(&mut self, x: u32, y: u32, coverage: u8) {
        if coverage == 0 {
            return;
        }
        let tile = self.tiles.entry((x / LIVE_TILE, y / LIVE_TILE)).or_insert_with(|| Tile {
            coverage: vec![0; (LIVE_TILE * LIVE_TILE) as usize],
            pixels: vec![0; (LIVE_TILE * LIVE_TILE * 4) as usize],
            image: None,
        });
        let at = ((y % LIVE_TILE) * LIVE_TILE + x % LIVE_TILE) as usize;
        if coverage <= tile.coverage[at] {
            return;
        }
        tile.coverage[at] = coverage;
        let mut alpha = f64::from(coverage) / 255.0 * self.opacity;
        let rgb = match &self.ink {
            LiveInk::Color(rgb) => *rgb,
            LiveInk::Checker => [if (x % 16 < 8) == (y % 16 < 8) { 204 } else { 255 }; 3],
            LiveInk::Source { image, offset } => {
                let (sx, sy) = (i64::from(x) + i64::from(offset[0]), i64::from(y) + i64::from(offset[1]));
                if sx < 0 || sy < 0 || sx >= i64::from(image.width()) || sy >= i64::from(image.height()) {
                    return;
                }
                let from = (sy as usize * image.width() as usize + sx as usize) * 4;
                let source = &image.data()[from..from + 4];
                alpha *= f64::from(source[3]) / 255.0;
                [source[0], source[1], source[2]]
            }
        };
        tile.pixels[at * 4..at * 4 + 3].copy_from_slice(&rgb);
        tile.pixels[at * 4 + 3] = (alpha * 255.0).round() as u8;
        tile.image = None;
    }

    /// 🧱️ Every touched tile with its origin in layer pixels; only tiles changed since the last call are rebuilt.
    pub fn images(&mut self) -> impl Iterator<Item = ((u32, u32), &Arc<RasterImage>)> {
        self.tiles.iter_mut().map(|(&(column, row), tile)| {
            let image = tile.image.get_or_insert_with(|| Arc::new(RasterImage::rgba8(LIVE_TILE, LIVE_TILE, Arc::new(tile.pixels.clone()))));
            ((column * LIVE_TILE, row * LIVE_TILE), &*image)
        })
    }
}
```

If `RasterImage` has no `width()`, `height()`, `data()`, the source image is the host's `semio_framework_pixels::RasterImage` (fields `width`, `height`, `pixels`); use those. The tile images are the canvas crate's type that `draw_image_arc` takes.

## 4. `S/✍️gesture/🦀️.rs`

- `PaintGesture` gets `pub(super) live: Option<live_stroke::LiveStroke>`.
- In `begin`, after `gesture.push(point)`: `gesture.live = host.live_stroke(tool, extent); if let (Some(live), Some(&first)) = (&mut gesture.live, gesture.points.first()) { live.extend(first); }`
- In `push`, where the point is appended: `self.points.push(point); if let Some(live) = self.live.as_mut() { live.extend(point); }`
- `rollover` needs no change: the live stroke keeps its own last sample.
- Mount: `#[path = "🖌️live-stroke/🦀️.rs"] pub(super) mod live_stroke;`

## 5. `S/🖌️pixel-tools/🦀️.rs`

```rust
    /// 🖌️ The live preview of a stroke of `tool` over `extent` layer pixels; `None` for tools without one.
    pub(super) fn live_stroke(&self, tool: &str, extent: (u32, u32)) -> Option<LiveStroke> {
        if matches!(tool, "gradient" | "bucket" | "smudge") {
            return None;
        }
        let retouch = matches!(tool, "clone" | "heal" | "dodge" | "burn");
        let hardness = if tool == "pencil" { 1.0 } else { f64::from(self.brush_hardness) };
        let color = self.stroke_preview_color(tool)?.to_rgba8();
        let ink = match tool {
            "clone" | "heal" => LiveInk::Source { image: self.live_source()?, offset: self.retouch_offset()? },
            "eraser" if self.paint_target == PaintTarget::Pixels => LiveInk::Checker,
            _ => LiveInk::Color([color.r, color.g, color.b]),
        };
        let opacity = match tool { "dodge" | "burn" => f64::from(self.brush_opacity) * 0.5, _ => f64::from(self.brush_opacity) };
        Some(LiveStroke::new(extent, f64::from(self.brush_size), hardness, opacity, retouch, ink))
    }
```

`live_source` returns the selected layer's image from `self.buffers.paint` (the key logic of `target`); `retouch_offset` reads the offset that `edit_params` puts in `EditParams::Retouch`. Both are small accessors to write next to `edit_params`.

## 6. `S/🖥️raster-host/🦀️.rs`, `build_current_scene`

`build_current_scene` takes `&mut self`, so borrow the gesture mutably. Replace the path block:

```rust
        let smudge = self.paint_gesture.as_ref().is_some_and(|gesture| gesture.live.is_none()).then(|| self.paint_gesture.as_ref().and_then(|gesture| self.stroke_preview_color(gesture.command.tool))).flatten();
        if let Some(gesture) = &mut self.paint_gesture {
            if isolated.is_none_or(|id| id == gesture.command.layer_id) {
                let world = cam * gesture.world;
                if let Some(live) = gesture.live.as_mut() {
                    for ((x, y), image) in live.images() {
                        raster::draw_image_arc(&mut scene, image, world * Affine::translate((f64::from(x), f64::from(y))));
                    }
                } else if let (Some(color), Some(point)) = (smudge, gesture.points.last()) {
                    scene.fill(FillRule::NonZero, world, color, None, &Circle::new(Point::new(point[0], point[1]), f64::from(self.brush_size) * 0.5));
                }
            }
        }
```

Smudge then shows the brush tip only; a full smudge preview needs the sequential kernel and is out of scope.

## 7. Selection

The wgpu host has no pixel selection coverage at hand in the preview. Give `LiveStroke` an `Option<Arc<Vec<u8>>>` and multiply `alpha` by `selection[y * width + x] / 255` once the host holds the coverage (same line as React's `cover`).

## 8. Manifests and test

- `S/📦️packages/🦀️rust/Cargo.toml`: `semio-framework-pixels-adjust = { path = "../../../../🔲️pixels/🎛️adjust/📦️packages/🦀️rust" }`.
- New `S/✍️gesture/🖌️live-stroke/🧪️tests/🦀️.rs`: read the React fixture `…/🖌️Paint2dHost/✍️editing/🖌️live-stroke/🧪️tests/🧫️fixtures/🔣️.json`, feed `path` to `LiveStroke::new`, composite the tiles over the same generated layer with `source over` (use the `image` dev-dependency's `Pixel::blend` as the third-party compositor), and compare with `paint_stroke_in_place` within 1 level per channel.

## Check after the build

- No seams between tiles at fractional zoom.
- `🧹️host-retirement` retires `paint_gesture`; confirm the tile `Arc`s are released through the canvas retirement the way other preview images are.
- `dodge` and `burn` draw white and black without the screen and multiply blend that React uses.

## 9. `P/🎛️adjust/🖌️retouch/🦀️.rs`: repaint what a new stamp raises

`paint` rewrites `self.pixels` from itself, so the job keeps the original beside it. In `struct BrushJob` add `original: Vec<u8>,`; in `new`, before the struct literal, `let original = pixels.clone();` and add `original,` to the literal. Then:

```rust
    /// 👣️ Stamps one further dab of a stroke in flight and repaints from the original pixels what it raised, for a job over
    /// the whole image: the samples then equal those of a job over every dab stamped so far.
    pub fn extend(&mut self, dab: Dab) -> Option<Rect> {
        let area = dab_box(dab, self.size, self.width, self.height).and_then(|area| intersect(area, self.rect))?;
        let mut changed: Option<Rect> = None;
        for y in area.y..area.y + area.height {
            for x in area.x..area.x + area.width {
                let at = (y - self.rect.y) as usize * self.rect.width as usize + (x - self.rect.x) as usize;
                let coverage = dab_coverage(dab, self.size, self.hardness, x, y) as u8;
                if coverage <= self.mask[at] {
                    continue;
                }
                self.mask[at] = coverage;
                self.pixels[at * 4..at * 4 + 4].copy_from_slice(&self.original[at * 4..at * 4 + 4]);
                self.paint(at);
                let pixel = Rect { x, y, width: 1, height: 1 };
                changed = Some(changed.map_or(pixel, |rect| union(rect, pixel)));
            }
        }
        changed
    }

    pub fn current(&self) -> &[u8] {
        &self.pixels
    }
```

Heal: `Tone` reads rows top to bottom. Build a `Tone` per call of `extend` over `brush_reach(area)` with cut windows of the original and the moved source, and pass it to `paint` (TypeScript: `BrushJob.extend` in `🎛️adjust/🟦️.ts`).

Smudge: add `pub fn follow(&mut self, dab: Dab) { self.dabs.push(dab); }` to `SmudgeStroke`; each new dab is step `steps() - 1`: read `window(step)`, `apply`, write back.

## 10. New `P/🎛️adjust/👣️live/🦀️.rs`

`LiveRetouch { pixels, trail: DabTrail, job: Option<BrushJob>, smudge: Option<SmudgeStroke>, touched }` with `new`, `extend(point) -> Option<Rect>` and `reset()`, method for method the TypeScript `LiveRetouch` at the end of `🎛️adjust/🟦️.ts`. Its test reads `P/🎛️adjust/🧪️tests/🧫️fixtures/🔣️.json` `strokes`, feeds the points one at a time and requires `expected` exactly (TypeScript: `✍️editing/🖌️live-stroke/🧪️tests/🪛️retouch.ts`).

## 11. `S/✍️gesture/🦀️.rs` and `S/🖥️raster-host/🦀️.rs`: preview through the compositor

- `PaintGesture` holds `retouch: Option<LiveRetouch>`, built in `begin` from the host's decoded layer image (`self.buffers.paint`), the session brush and the gesture's offset and tonal range.
- On `push`: `if let Some(rect) = retouch.extend(sixteenths(point))`, then once per frame put a new `Arc<RasterImage>` of `retouch.pixels` under the layer's image key in `self.buffers.paint` (keep the original `Arc` in the gesture) and invalidate the composite. On release, cancel or abort put the original back.
- Every stack is then right by construction: blend modes, clipping, masks, adjustments and groups go through the same compositor as the result.

## 12. Still to design: damage of one rectangle

`RetainedComposite` keeps `Base { plan, stale }` and recomposites only stale tiles, but an image that changes identity marks its whole layer. For cost that follows the stamp:

- add `RetainedComposite::damage(layer_id, rect)` which maps `rect` through the layer's world transform onto tile indices of `base.plan` and pushes them to `stale`, keeping the plan;
- copying the whole layer into a new `Arc` per frame also has to go: the buffer map needs an image that can be written in place while the composite job is idle, or tiled pixel sources.

I have not read `CompositePlan` closely enough to write this as code. Without it the wgpu retouch preview recomposites the layer's full area each frame: correct, but too slow for large layers.

## 13. Point cap

`fit_points` on release already keeps retouch strokes at 120 samples. Fit while drawing as well (at 120, down to 90, then `LiveRetouch::reset` and replay), so the preview shows the samples that are sent. React does this in `fitRetouch`.
