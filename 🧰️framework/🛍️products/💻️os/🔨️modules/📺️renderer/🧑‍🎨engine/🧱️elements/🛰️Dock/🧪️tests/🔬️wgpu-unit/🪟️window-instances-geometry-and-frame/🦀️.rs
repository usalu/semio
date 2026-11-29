/// 🪟️ Window instances, geometry and frame: concrete window instances, stale kind focus, split extents, stack content rects, the icon slot, the frame clip, owned chips and the cap depth.

#[test]
fn concrete_window_instances_round_trip_without_kind_collapse() {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct ExpectedWindow {
        id: String,
        window_kind_id: String,
    }
    #[derive(serde::Deserialize)]
    struct Fixture {
        layout: WindowLayout,
        expected: Vec<ExpectedWindow>,
    }
    let fixture: Fixture = serde_json::from_str(fixture_text!("../../../🧫️fixtures/🪟️concrete-window-instances.json")).expect("concrete window fixture");
    let mut dock = DockState::from_app(&sample_app(&["canvas"], Some(fixture.layout)), Some("canvas-copy"));
    let actual = dock.window_instances();
    assert_eq!(actual, fixture.expected.iter().map(|window| (window.id.clone(), window.window_kind_id.clone())).collect::<Vec<_>>());
    assert_eq!(dock.active_window_id.as_deref(), Some("canvas-copy"));
    let DockNode::Stack { windows, .. } = &dock.root else { panic!("fixture root must be a stack") };
    let labels = HashMap::from([("canvas".to_string(), "Canvas".to_string())]);
    let mut atlas = FontAtlas::builtin();
    let chrome = layout_stack_cap(windows, &labels, &HashMap::new(), &mut atlas, &Theme::default(), Rect::new(0.0, 0.0, 640.0, 480.0), 0);
    assert_eq!(chrome.groups[0].tabs.iter().map(|tab| tab.label.as_str()).collect::<Vec<_>>(), vec!["Canvas", "Canvas"]);
    let payload = DockDragPayload { kind: DockDragKind::Tab, window_id: "canvas-copy".into(), window_kind_id: "canvas".into(), template_id: None, source_path: Vec::new(), tab_index: 1, ghost_label: "Canvas copy".into() };
    assert!(dock.apply_drop(&payload, &DockDropZone::RootSplit { side: DockSide::Right }));
    assert_eq!(dock.window_kind_id("canvas-copy"), Some("canvas"));
    let persisted = serde_json::to_value(dock.to_window_layout()).expect("persisted layout");
    assert!(persisted.to_string().contains("canvas-copy"));
}

#[test]
fn stale_kind_focus_falls_back_to_the_first_authored_instance() {
    let root = DockNode::Row(vec![
        (DockNode::Stack { windows: vec![DockStackTab::instance("canvas-top", "canvas", WindowStackCorner::TopLeft)], active: "canvas-top".into() }, 1.0),
        (DockNode::Stack { windows: vec![DockStackTab::instance("canvas-perspective", "canvas", WindowStackCorner::TopLeft)], active: "canvas-perspective".into() }, 2.0),
    ]);
    let app = sample_app(&["canvas"], Some(WindowLayout { root: dock_node_to_layout_root(&root) }));
    let dock = DockState::from_app(&app, Some("canvas"));
    assert_eq!(dock.active_window_id.as_deref(), Some("canvas-top"));
    assert_eq!(dock.active_stack.as_deref(), Some([0].as_slice()));
}

#[test]
fn split_axis_extent_uses_row_width_not_canvas_max() {
    let mut dock = DockState::from_app(&sample_app(&["a", "b"], None), Some("a"));
    dock.root = DockNode::Column(vec![(DockNode::Row(vec![(stack_with("a"), 0.5), (stack_with("b"), 0.5)]), 0.5), (stack_with("c"), 0.5)]);
    let canvas = Rect::new(0.0, 0.0, 1000.0, 800.0);
    let separator = Theme::default().gap_standard;
    let row_extent = dock.split_axis_extent(&vec![0], canvas, separator).unwrap();
    assert!((row_extent - (1000.0 - separator)).abs() < 0.1);
    let col_extent = dock.split_axis_extent(&vec![], canvas, separator);
    assert!((col_extent.unwrap() - (800.0 - separator)).abs() < 0.1);
    let nested_extent = dock.split_axis_extent(&vec![0], canvas, separator).unwrap();
    assert!((nested_extent - (1000.0 - separator)).abs() < 0.1);
}

#[test]
fn row_layout_stack_content_rects_match_per_window() {
    let layout = create_default_layout(&["flow".into(), "preview".into()], Axis::Horizontal, Some(&[0.68, 0.32]), Some(&["Flow".into(), "Preview".into()]));
    let app = sample_app(&["flow", "preview"], Some(layout));
    let dock = DockState::from_app(&app, Some("flow"));
    let canvas = Rect::new(0.0, 0.0, 1200.0, 800.0);
    let theme = Theme::default();
    let mut atlas = FontAtlas::builtin();
    let labels = HashMap::from([("flow".into(), "Flow".into()), ("preview".into(), "Preview".into())]);
    let placements = dock.stack_body_rects(canvas, &theme, &labels, &mut atlas);
    assert_eq!(placements.len(), 2);
    let flow_rect = placements.iter().find(|(_, _, id)| id == "flow").map(|(_, rect, _)| *rect);
    let preview_rect = placements.iter().find(|(_, _, id)| id == "preview").map(|(_, rect, _)| *rect);
    let flow_rect = flow_rect.expect("flow body rect");
    let preview_rect = preview_rect.expect("preview body rect");
    assert!(flow_rect.w > preview_rect.w);
    assert!((preview_rect.x - (flow_rect.x + flow_rect.w)).abs() < 0.01, "📐️ abutting frames share one edge");
    assert!(flow_rect.h > 0.0 && preview_rect.h > 0.0);
}

#[test]
fn dock_tab_content_width_reserves_icon_slot() {
    let theme = Theme::default();
    let mut atlas = FontAtlas::builtin();
    let label = "Main";
    let with_icon = dock_tab_content_width(&mut atlas, &theme, label);
    let text_only = atlas.measure_text(label, theme.font_size_small).0 + theme.padding_standard * 2.0;
    assert!(with_icon > text_only);
}

#[test]
fn window_frame_clips_content_to_one_rectangle_with_chips_inside() {
    let frame = WindowFrame::from_measured_top(Rect::new(10.0, 20.0, 300.0, 200.0), 80.0, 60.0, 32.0);
    assert_eq!(frame.content_clip_rect(), Rect::new(10.0, 20.0, 300.0, 200.0));
    assert_eq!(frame.chip_regions().iter().map(|region| region.rect).collect::<Vec<_>>(), vec![Rect::new(10.0, 20.0, 80.0, 32.0), Rect::new(250.0, 20.0, 60.0, 32.0)]);
    assert!(frame.chip_regions().iter().all(|region| region.rect.x >= 10.0 && region.rect.x + region.rect.w <= 310.0 && region.rect.y >= 20.0 && region.rect.y + region.rect.h <= 220.0));
    assert_eq!(frame.clearance_rect(), Rect::new(10.0, 52.0, 300.0, 168.0));
    assert!(frame.contains(150.0, 30.0), "the space between chips is content, not a cutout");
    assert_eq!(frame.chip_at(150.0, 30.0), None);
}

#[test]
fn document_panes_start_below_the_chip_rows_and_edgeless_panes_stay_full_bleed() {
    let rect = Rect::new(10.0, 20.0, 300.0, 200.0);
    let frame = WindowFrame::new(rect, WindowFrameEdge::new(32.0, vec![WindowFrameChip::new(0.0, 80.0)]), WindowFrameEdge::new(16.0, vec![WindowFrameChip::new(100.0, 200.0)]));
    assert_eq!(pane_document_rect(rect, Some(&frame), false), Rect::new(10.0, 52.0, 300.0, 152.0), "text and form panes get both chip-row depths as clearance");
    assert_eq!(pane_document_rect(rect, Some(&frame), true), rect, "scene, canvas and map panes are full-bleed");
    assert_eq!(pane_document_rect(rect, None, false), rect, "a pane without a frame fills its rect");
    let chipless = WindowFrame::new(rect, WindowFrameEdge::default(), WindowFrameEdge::default());
    assert_eq!(pane_document_rect(rect, Some(&chipless), false), rect, "no chip row, no clearance");
}

#[test]
fn first_laid_out_pane_rect_follows_the_declared_window_kind_not_the_late_host_registration() {
    use semio_ui_declaration::ui::SurfaceKind;
    let rect = Rect::new(10.0, 20.0, 300.0, 200.0);
    let frame = WindowFrame::new(rect, WindowFrameEdge::new(32.0, vec![WindowFrameChip::new(0.0, 80.0)]), WindowFrameEdge::new(16.0, vec![WindowFrameChip::new(100.0, 200.0)]));
    #[derive(serde::Deserialize)]
    struct Cases { edgeless: Vec<SurfaceKind>, document: Vec<SurfaceKind> }
    let cases: Cases = serde_json::from_str(fixture_text!("../../../🧫️fixtures/surface-content.json")).unwrap();
    for kind in cases.edgeless {
        assert_eq!(kind_pane_document_rect(rect, Some(&frame), Some(&kind)), rect);
    }
    for kind in cases.document {
        assert_eq!(kind_pane_document_rect(rect, Some(&frame), Some(&kind)), frame.clearance_rect());
    }
    assert_eq!(kind_pane_document_rect(rect, Some(&frame), None), Rect::new(10.0, 52.0, 300.0, 152.0), "an undeclared kind is document-like");
    assert_eq!(kind_pane_document_rect(rect, None, Some(&SurfaceKind::World3d)), rect);
}

#[test]
fn window_frame_matches_the_shared_cases_for_merging_bottom_and_containment() {
    let normalized = WindowFrame::new(
        Rect::new(0.0, 0.0, 200.0, 100.0),
        WindowFrameEdge::new(24.0, vec![WindowFrameChip::new(160.0, 220.0), WindowFrameChip::new(60.25, 90.0), WindowFrameChip::new(0.0, 60.0), WindowFrameChip::new(90.25, 120.0)]),
        WindowFrameEdge::new(16.0, vec![WindowFrameChip::new(80.0, 120.0), WindowFrameChip::new(0.0, 40.0)]),
    );
    assert_eq!(normalized.top.chips, vec![WindowFrameChip::new(0.0, 120.0), WindowFrameChip::new(160.0, 200.0)]);
    let frame = WindowFrame::new(
        Rect::new(0.0, 0.0, 200.0, 100.0),
        WindowFrameEdge::new(24.0, vec![WindowFrameChip::new(160.0, 200.0), WindowFrameChip::new(0.0, 60.0)]),
        WindowFrameEdge::new(16.0, vec![WindowFrameChip::new(80.0, 120.0), WindowFrameChip::new(0.0, 40.0)]),
    );
    assert_eq!(frame.chip_regions().iter().map(|region| region.rect).collect::<Vec<_>>(), vec![Rect::new(0.0, 0.0, 60.0, 24.0), Rect::new(160.0, 0.0, 40.0, 24.0), Rect::new(0.0, 84.0, 40.0, 16.0), Rect::new(80.0, 84.0, 40.0, 16.0)]);
    assert_eq!(frame.safe_clearances(), WindowFrameSafeClearances { top: 24.0, right: 0.0, bottom: 16.0, left: 0.0 });
    for (x, y) in [(20.0, 12.0), (140.0, 12.0), (100.0, 50.0), (60.0, 92.0), (100.0, 92.0)] {
        assert!(frame.contains(x, y), "({x}, {y}) lies in the frame");
    }
    assert!(!frame.contains(200.5, 50.0));
}

#[test]
fn small_stack_contains_corner_glass_controls_and_drop_targets() {
    let theme = Theme::default();
    let mut atlas = FontAtlas::builtin();
    let labels = HashMap::new();
    let bounds = Rect::new(40.0, 60.0, 48.0, 12.0);
    for corner in [WindowStackCorner::TopLeft, WindowStackCorner::TopRight, WindowStackCorner::BottomLeft, WindowStackCorner::BottomRight] {
        let mut dock = DockState::from_app(&sample_app(&["window"], None), Some("window"));
        dock.root = DockNode::Stack { windows: vec![DockStackTab::instance("window", "window", corner)], active: "window".into() };
        let mut input = InputState::<ActionDescriptor>::default();
        let mut draw = DrawList::default();
        let inside = |r: Rect| r.x >= bounds.x && r.y >= bounds.y && r.x + r.w <= bounds.x + bounds.w && r.y + r.h <= bounds.y + bounds.h;
        dock.paint_chrome(&mut DockRenderContext { draw: &mut draw, atlas: &mut atlas, icons: &IconAtlas::default(), input: &mut input, theme: &theme, window_labels: &labels, window_icon_ids: &HashMap::new(), control_names: None }, bounds, false);
        assert_eq!(draw.glass_regions.len(), 1);
        assert!(draw.glass_regions.iter().all(|g| inside(Rect::new(g.rect[0], g.rect[1], g.rect[2], g.rect[3]))));
        assert!(input.staged_hits().iter().all(|hit| inside(hit.rect)));
        assert!(dock.stack_corner_tab_bar_rects(bounds, &theme, &mut atlas, &labels).iter().all(|(_, _, rect, _)| inside(*rect)));
    }
}

#[test]
fn dock_stack_glass_and_hits_exist_only_on_owned_chips() {
    let mut dock = DockState::from_app(&sample_app(&["a", "b"], None), Some("a"));
    dock.root = stack_tabs(&["a", "b"], "a");
    let bounds = Rect::new(0.0, 0.0, 600.0, 400.0);
    let theme = Theme::default();
    let mut atlas = FontAtlas::builtin();
    let icons = IconAtlas::default();
    let mut input = InputState::<ActionDescriptor>::default();
    let mut draw = DrawList::default();
    let labels = HashMap::from([("a".into(), "A".into()), ("b".into(), "B".into())]);
    let icon_ids = HashMap::new();
    let layout = layout_stack_cap(&tabs(&["a", "b"]), &labels, &icon_ids, &mut atlas, &theme, bounds, 0);
    let mut ctx = DockRenderContext { draw: &mut draw, atlas: &mut atlas, icons: &icons, input: &mut input, theme: &theme, window_labels: &labels, window_icon_ids: &icon_ids, control_names: None };
    dock.paint_chrome(&mut ctx, bounds, false);
    assert_eq!(draw.glass_regions.len(), 1, "one top-left corner group chip for both tabs");
    assert!(draw.glass_regions.iter().all(|region| Rect::new(region.rect[0], region.rect[1], region.rect[2], region.rect[3]).y >= bounds.y && region.rect[1] + region.rect[3] <= bounds.y + bounds.h), "chip glass lies inside the frame");
    assert!(input.staged_hits().iter().any(|hit| hit.control_id.as_deref() == Some("dock.tab..a")));
    assert!(input.staged_hits().iter().any(|hit| hit.control_id.as_deref() == Some("dock.tab..a.close")));
    assert!(input.staged_hits().iter().any(|hit| hit.control_id.as_deref() == Some("dock.tab..a.focus")));
    assert!(!input.staged_hits().iter().any(|hit| hit.control_id.as_deref().is_some_and(|id| id.starts_with("dock.focus.") || id.starts_with("dock.close."))));
    assert!(!input.staged_hits().iter().any(|hit| hit.control_id.as_deref().is_some_and(|id| id.starts_with("dock.stack."))));
    let _ = layout;
}

#[test]
fn dock_cap_depth_is_control_plus_padding_with_inset_actions_and_active_fill() {
    let mut dock = DockState::from_app(&sample_app(&["a", "b"], None), Some("a"));
    dock.root = stack_tabs(&["a", "b"], "a");
    dock.active_stack = Some(Vec::new());
    let bounds = Rect::new(10.0, 20.0, 600.0, 400.0);
    let mut theme = Theme::default();
    theme.control_height = 24.0;
    theme.padding_standard = 8.0;
    theme.navbar_height = 52.0;
    let cap_depth = 40.0;
    assert_eq!(dock_cap_depth(&theme), cap_depth);
    assert_ne!(dock_cap_depth(&theme), theme.navbar_height);
    assert_eq!(stack_tab_bar_rect(bounds, &theme).h, cap_depth);

    let mut atlas = FontAtlas::builtin();
    let icons = IconAtlas::default();
    let mut input = InputState::<ActionDescriptor>::default();
    let mut draw = DrawList::default();
    let labels = HashMap::from([("a".into(), "A".into()), ("b".into(), "B".into())]);
    let icon_ids = HashMap::new();
    let action_count = dock_tab_actions(dock.show_maximize(), false).len();
    let layout = layout_stack_cap(&tabs(&["a", "b"]), &labels, &icon_ids, &mut atlas, &theme, bounds, action_count);
    assert!(layout.groups.iter().flat_map(|group| &group.tabs).all(|tab| tab.rect.h == cap_depth));
    let frame = stack_window_frame(bounds, &theme, &layout);
    assert_eq!(frame.content_clip_rect(), bounds);
    assert_eq!(frame.safe_clearances().top, cap_depth);
    assert_eq!(frame.clearance_rect().y, bounds.y + cap_depth);
    let active_rect = layout.groups.iter().flat_map(|group| &group.tabs).find(|tab| tab.window_id == "a").expect("active tab").rect;

    let mut ctx = DockRenderContext { draw: &mut draw, atlas: &mut atlas, icons: &icons, input: &mut input, theme: &theme, window_labels: &labels, window_icon_ids: &icon_ids, control_names: None };
    dock.paint_chrome(&mut ctx, bounds, false);
    let selected = [theme.selected.r, theme.selected.g, theme.selected.b, theme.selected.a];
    assert!(
        draw.layers.iter().flat_map(|layer| layer.ui_instances.iter()).any(|instance| instance.rect == [active_rect.x, active_rect.y, active_rect.w, active_rect.h] && instance.color == selected),
        "globally active selected tab owns the full cap fill"
    );

    let select = input.staged_hits().iter().find(|hit| hit.control_id.as_deref() == Some("dock.tab..a")).expect("select hit");
    assert_eq!((select.rect.y, select.rect.h), (bounds.y, cap_depth));
    for suffix in ["focus", "close", "drag"] {
        let id = format!("dock.tab..a.{suffix}");
        let action = input.staged_hits().iter().find(|hit| hit.control_id.as_deref() == Some(id.as_str())).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!((action.rect.y, action.rect.h), (bounds.y + theme.padding_standard, theme.control_height));
    }
}
