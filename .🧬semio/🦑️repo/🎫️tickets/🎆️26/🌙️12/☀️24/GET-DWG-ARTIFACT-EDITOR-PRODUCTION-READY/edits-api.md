# 🧭️ `semio-s-artifact-stdio-dwg-edits` public API

Crate folder `AC/🧭️edits`, dependency line `semio-s-artifact-stdio-dwg-edits = { workspace = true }`, everything at the crate root.
Every operation is pure: `fn(&DwgLogicalDrawing, &DwgHeaderVariables, args…) -> Result<DwgEdit, DwgEditFault>`. Below `d`/`h` stand for those two and the `Result` is implied. Points are `[f64; 2]`, angles radians CCW. Selection ids are handles.

```rust
pub struct DwgEdit { pub mutations: Vec<DwgMutation>, pub selection: Vec<u64> }
impl DwgEdit { pub fn changed_handles(&self) -> Vec<u64>; pub fn is_empty(&self) -> bool; }   // changed = for DwgScene::update
pub enum DwgEditFault { NonFinite, Degenerate, OutOfRange, EmptySelection, MissingObject, NotAnEntity, Unsupported, LockedLayer, NoIntersection,
    InvalidName, DuplicateName, LayerZero, CurrentLayer, InUse, BrokenDocument, InvalidClipboard }
impl DwgEditFault { pub fn code(&self) -> &'static str; pub fn label(&self) -> LocalizedLabel; }   // EN + DE
pub enum DwgEditSpace { Model, Layout(u64), Block(u64) }              // layout handle or block record handle
pub enum DwgEditColor { ByLayer, ByBlock, Aci(u8), True(u32) }        // True = 0xRRGGBB
pub enum DwgEditLinetype { ByLayer, ByBlock, Continuous, Named(u64) } // Named = linetype record handle
pub enum DwgEditLineweight { ByLayer, ByBlock, Default, Millimetres(f64) }
pub struct DwgEditVertex { pub point: [f64; 2], pub bulge: f64 }
pub enum DwgEditGrip { Vertex(usize), Midpoint(usize), Center, Quadrant(usize), Insertion, Control(usize), Node } // = DwgGripKind
pub enum DwgEditOrder { Front, Back, Above(u64), Below(u64) }
pub enum DwgBlockSource { Keep, Convert, Delete }
pub enum DwgEditProperty { Start([f64;2]), End([f64;2]), Center([f64;2]), Position([f64;2]), Radius(f64), StartAngle(f64), EndAngle(f64),
    MajorAxis([f64;2]), AxisRatio(f64), StartParameter(f64), EndParameter(f64), Value(String), Height(f64), Rotation(f64), WidthFactor(f64),
    Oblique(f64), HorizontalAlignment(u16), VerticalAlignment(u16), Scale([f64;2]), Closed(bool), ConstantWidth(f64), Elevation(f64), Thickness(f64) }

// create (current layer, colour, linetype, linetype scale, lineweight from the header)
create_line(d,h, space, start, end)
create_polyline(d,h, space, vertices: &[DwgEditVertex], closed: bool)
create_rectangle(d,h, space, corner, opposite)
create_polygon(d,h, space, center, radius: f64, sides: u32, inscribed: bool, rotation: f64)
create_circle(d,h, space, center, radius)
create_arc(d,h, space, center, radius, start_angle, end_angle)
create_arc_three_points(d,h, space, start, through, end)
create_ellipse(d,h, space, center, major_axis: [f64;2], ratio, start_parameter, end_parameter)
create_spline(d,h, space, control_points: &[[f64;2]], degree: u32, closed: bool)
create_point(d,h, space, at)
create_text(d,h, space, at, height, rotation, value: &str)
create_insert(d,h, space, block: u64, at, scale: [f64;2], rotation)
create_linear_dimension(d,h, space, first, second, line_point, rotation)
create_aligned_dimension(d,h, space, first, second, line_point)
create_mtext(d,h, space, at, width, height, rotation, value: &str)
create_hatch(d,h, space, loops: &[Vec<DwgEditVertex>], pattern: Option<(angle, spacing)>)   // None = solid
create_leader(d,h, space, points: &[[f64;2]])
create_radius_dimension(d,h, space, circle_or_arc: u64, text_point)
create_diameter_dimension(d,h, space, circle_or_arc: u64, text_point)
create_angular_dimension(d,h, space, vertex, first, second, arc_point)

// modify
move_entities(d,h, handles: &[u64], delta)        copy_entities(d,h, handles, delta)
rotate_entities(d,h, handles, center, angle)      scale_entities(d,h, handles, center, factor: f64)
mirror_entities(d,h, handles, axis_start, axis_end, keep_source: bool)
align_entities(d,h, handles, source: [[f64;2];2], target: [[f64;2];2], scale: bool)
erase_entities(d,h, handles)
offset_entity(d,h, handle, distance: f64, side: [f64;2])
trim_entity(d,h, target: u64, cutters: &[u64], pick)      // empty cutters = every other entity of the space
extend_entity(d,h, target: u64, boundaries: &[u64], pick)
fillet_entities(d,h, first, first_pick, second, second_pick, radius)
chamfer_entities(d,h, first, first_pick, second, second_pick, first_distance, second_distance)
explode_entities(d,h, handles)      join_entities(d,h, handles)
break_entity(d,h, handle, first, second)          reverse_entities(d,h, handles)
move_grip(d,h, handle, grip: DwgEditGrip, to)
array_rectangular(d,h, handles, rows: u32, columns: u32, row_spacing, column_spacing)
array_polar(d,h, handles, center, count: u32, angle: f64, rotate_items: bool)
match_properties(d,h, source: u64, targets: &[u64])
reorder_entities(d,h, handles, order: DwgEditOrder)

// properties
set_layer(d,h, handles, layer: u64)               set_color(d,h, handles, DwgEditColor)
set_linetype(d,h, handles, DwgEditLinetype)       set_linetype_scale(d,h, handles, f64)
set_lineweight(d,h, handles, DwgEditLineweight)   set_visibility(d,h, handles, visible: bool)
set_property(d,h, handles, DwgEditProperty)

// layers (layer = layer record handle)
add_layer(d,h, name: &str, color: DwgEditColor)   rename_layer(d,h, layer, name: &str)
delete_layer(d,h, layer, move_to: u64)            set_current_layer(d,h, layer)
set_layer_color(d,h, layer, DwgEditColor)         set_layer_linetype(d,h, layer, linetype: u64)
set_layer_lineweight(d,h, layer, DwgEditLineweight)
set_layer_on | set_layer_frozen | set_layer_locked | set_layer_plottable (d,h, layer, bool)

// blocks, layouts, clipboard
create_block(d,h, name: &str, handles, base: [f64;2], source: DwgBlockSource)   // selection = the new insert (Convert)
rename_block(d,h, block: u64, name: &str)         delete_block(d,h, block)      purge_unused(d,h)
add_layout(d,h, name: &str)                       rename_layout(d,h, layout, name: &str)
delete_layout(d,h, layout)                        reorder_layouts(d,h, order: &[u64])
copy_to_clipboard(d,h, handles, base: [f64;2]) -> Result<String, DwgEditFault>
paste_clipboard(d,h, clipboard: &str, space, at: [f64;2])
```

## Mutation
`DwgMutation::EditObjects(EditObjects { put, removed, owned, layers, handle_seed, current_layer })` (kind `edit-objects`). `SetDrawing` stays for whole-document replacement only; editor actions must use the edits' mutations.

## Notes
`purge_unused` removes unused blocks and layers. `delete_layout` refuses the active paper space. Attribute values are set with `set_property(.., Value)` on the attribute handle.
