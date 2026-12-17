use backing::PrimitiveBacking;

#[derive(Clone, Copy)]
struct Rgba { r: f32, g: f32, b: f32, a: f32 }
const BLACK: Rgba = Rgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };

#[derive(Clone, Copy)]
struct UiInstance { params: [f32; 4] }
impl UiInstance {
    fn solid(_: [f32; 4], _: Rgba) -> Self { Self { params: [0.0; 4] } }
    fn glyph(_: [f32; 4], _: Rgba, _: [f32; 4]) -> Self { Self { params: [0.0; 4] } }
    fn raster(_: [f32; 4], _: [f32; 4], _: f32) -> Self { Self { params: [0.0; 4] } }
    fn raster_affine(_: [f32; 4], _: [f32; 4], _: f32, _: [f32; 6]) -> Self { Self { params: [0.0; 4] } }
}

#[derive(Clone, Copy)]
struct VectorVertex { position: [f32; 2], color: [f32; 4] }

#[derive(Default)]
struct DrawLayer {
    scissor: Option<ScissorRect>,
    clip: Option<ClipRegion>,
    foreground_of: Option<usize>,
    group: Option<u8>,
    ui_instances: Vec<UiInstance>,
    overlay_ui_instances: Vec<UiInstance>,
    vector_vertices: Vec<VectorVertex>,
    overlay_vector_vertices: Vec<VectorVertex>,
    raster_instances: Vec<(String, UiInstance)>,
    overlay_raster_instances: Vec<(String, UiInstance)>,
}

struct DrawList {
    layers: Vec<DrawLayer>,
    clip_stack: Vec<ClipRegion>,
    scissor_stack: Vec<ScissorRect>,
    retained_output: Option<RetainedOutputGrant>,
    overlay_route: u32,
    prepared_items: usize,
    prepared_bytes: usize,
}

#[derive(Debug, PartialEq, Eq)]
enum RetainedOutputError { LimitExceeded, NoActiveGrant, Capacity, Allocation }

impl DrawList {
    fn new(capacity: usize) -> Self {
        Self {
            layers: vec![DrawLayer::default()], clip_stack: Vec::new(), scissor_stack: Vec::new(), overlay_route: 0, prepared_items: 0, prepared_bytes: 0,
            retained_output: Some(RetainedOutputGrant {
                item_limit: usize::MAX, byte_limit: capacity, items: 0, bytes: 0, faulted: false,
                backing: Some(PrimitiveBacking::new(capacity)),
            }),
        }
    }

    fn active_foreground_of(&self) -> Option<usize> { None }
    fn active_group(&self) -> Option<u8> { None }
    fn begin_clip_region(&mut self, _: ClipRegion) -> bool { unreachable!("layered test always uses paid backing") }
    fn active_layer(&mut self) -> &mut DrawLayer { self.layers.last_mut().unwrap() }
}

#[test]
fn shared_capacity_matches_the_independent_ledger_across_many_lanes() {
    let mut budget = PrimitiveBacking::new(SCENARIO_BYTES);
    let mut lanes: [Vec<u64>; 3] = std::array::from_fn(|_| Vec::new());
    for &(lane, count, admitted, length, capacity, remaining) in SCENARIO {
        let values = &mut lanes[lane];
        let success = budget.reserve(values, count);
        if success {
            values.resize(values.len() + count, 0);
        }
        assert_eq!((success, values.len(), values.capacity()), (admitted, length, capacity));
        let mut witness = budget;
        assert!(witness.charge(remaining));
        assert!(!witness.charge(1));
    }
}

#[test]
fn exact_emitters_reserve_all_six_lanes_over_layer_transitions() {
    let mut draw = DrawList::new(2048);
    let rect = [1.0, 2.0, 12.0, 14.0];
    draw.push_solid(rect, BLACK);
    draw.push_line(1.0, 2.0, 3.0, 4.0, BLACK, 1.0);
    draw.push_raster_quad_affine("first", rect, rect, 1.0, [0.0; 6]);
    draw.layers.push(DrawLayer::default());
    draw.push_glyph_overlay(rect, BLACK, rect);
    draw.push_line_overlay(1.0, 2.0, 3.0, 4.0, BLACK, 1.0);
    draw.push_triangle_fan_overlay(&[[0.0, 0.0], [1.0, 2.0], [3.0, 4.0]], BLACK);
    draw.overlay_route = 1;
    draw.push_rounded_raster_quad("second", rect, rect, 1.0, 3.0);
    assert_eq!(draw.layers[0].ui_instances.len(), 1);
    assert_eq!(draw.layers[0].vector_vertices.len(), 6);
    assert_eq!(draw.layers[0].raster_instances[0].0, "first");
    assert_eq!(draw.layers[1].overlay_ui_instances.len(), 1);
    assert_eq!(draw.layers[1].overlay_vector_vertices.len(), 9);
    assert_eq!(draw.layers[1].overlay_raster_instances[0].0, "second");
    assert_eq!(draw.layers[0].overlay_raster_instances.capacity(), 0);
    assert!(draw.finish_retained_output().is_ok());
}

#[test]
fn raster_backing_refusal_latches_and_prevents_later_payloads() {
    let bytes = size_of::<UiInstance>() + "é".len();
    let mut draw = DrawList::new(bytes);
    draw.push_raster_quad_affine("é", [0.0; 4], [0.0; 4], 1.0, [0.0; 6]);
    assert!(draw.layers[0].raster_instances.is_empty());
    assert!(draw.layers[0].raster_instances.capacity() == 0);
    let mut draw = DrawList::new(size_of::<(String, UiInstance)>() + 2);
    draw.push_raster_quad_affine("é", [0.0; 4], [0.0; 4], 1.0, [0.0; 6]);
    draw.layers.push(DrawLayer::default());
    draw.push_solid([0.0; 4], BLACK);
    draw.push_solid([0.0; 4], BLACK);
    assert_eq!(draw.layers[0].raster_instances[0].0, "é");
    assert!(draw.layers[1].ui_instances.is_empty());
    assert_eq!(draw.finish_retained_output(), Err(RetainedOutputError::LimitExceeded));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ScissorRect { x: u32, y: u32, w: u32, h: u32 }

impl ScissorRect {
    fn intersect(&self, other: &Self) -> Self {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let w = (self.x + self.w).min(other.x + other.w).saturating_sub(x);
        let h = (self.y + self.h).min(other.y + other.h).saturating_sub(y);
        Self { x, y, w, h }
    }
}

#[derive(Clone)]
struct PagedVec<T>(Vec<T>);
impl<T> PagedVec<T> {
    fn new() -> Self { Self(Vec::new()) }
    fn len(&self) -> usize { self.0.len() }
    fn iter(&self) -> std::slice::Iter<'_, T> { self.0.iter() }
    fn has_reserved_slot(&self) -> bool { self.0.len() < self.0.capacity() }
    fn next_allocation_bytes(&self) -> Result<usize, ()> { Ok(size_of::<T>() * 4) }
    fn reserve_one_cold(&mut self, paid: usize) -> Result<(), ()> {
        if paid != self.next_allocation_bytes()? { return Err(()); }
        self.0.try_reserve_exact(4).map_err(|_| ())
    }
    fn push_reserved(&mut self, value: T) -> Result<(), ()> {
        if !self.has_reserved_slot() { return Err(()); }
        self.0.push(value);
        Ok(())
    }
}
impl<T> FromIterator<T> for PagedVec<T> {
    fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Self { Self(it.into_iter().collect()) }
}

#[derive(Clone)]
struct ClipRegion { scissors: PagedVec<ScissorRect> }

#[test]
fn nested_clip_backing_is_paid_before_stack_or_layer_changes() {
    let mut draw = DrawList::new(2048);
    assert!(draw.begin_scanline_clip(&[[2, 1, 4, 3], [8, 1, 4, 3]]));
    assert!(draw.begin_scanline_clip(&[[0, 2, 12, 4]]));
    let nested: Vec<_> = draw.layers.last().unwrap().clip.as_ref().unwrap().scissors.iter().copied().collect();
    assert_eq!(nested, vec![ScissorRect { x: 2, y: 2, w: 4, h: 2 }, ScissorRect { x: 8, y: 2, w: 4, h: 2 }]);
    assert_eq!(draw.retained_layer_clip(1).unwrap().unwrap().scissors.len(), 2);
    assert!(draw.finish_retained_output().is_ok());

    let mut denied = DrawList::new(2048);
    denied.retained_output.as_mut().unwrap().backing = Some(PrimitiveBacking::new(
        size_of::<ClipRegion>() + 8 * size_of::<ScissorRect>() - 1,
    ));
    assert!(!denied.begin_scanline_clip(&[[0, 0, 1, 1]]));
    assert!(denied.clip_stack.is_empty());
    assert_eq!(denied.layers.len(), 1);
    assert_eq!(denied.finish_retained_output(), Err(RetainedOutputError::LimitExceeded));
}
