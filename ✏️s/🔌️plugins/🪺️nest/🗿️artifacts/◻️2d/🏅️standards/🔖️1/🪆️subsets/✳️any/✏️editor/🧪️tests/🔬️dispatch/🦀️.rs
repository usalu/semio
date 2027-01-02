//! 🧪️ Editor dispatch regression tests.
    fn test_placement_change(change: &crate::mutations::change_copy_states::CopyStateChange) -> crate::mutations::change_placement::ChangePlacement {
        use crate::mutations::change_copy_states::CopyState2d;
        let placed = |state: &CopyState2d| match state { CopyState2d::Placed { placement } => Some(placement.clone()), _ => None };
        crate::mutations::change_placement::ChangePlacement { expected: placed(&change.expected), replacement: placed(&change.replacement) }
    }
    use super::*;
    use semio_framework_value::DslValue;
    use semio_plugin::ArtifactEditor;

    #[test]
    fn minimum_grade_edits_reach_solver() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/minimum-grade.json")).unwrap();
        let Nest2dMutation::CreatePart(create) = new_part("part".into(), None, 10.0, 10.0, 1).unwrap() else { panic!("part") };
        let mut part = create.part;
        for case in fixture["cases"].as_array().unwrap() {
            part = changed_part(part, "minimumGrade", case["value"].as_str().unwrap()).unwrap();
            let document = Nest2dSnapshot { parts: vec![part.clone()], ..Default::default() };
            let expected = case["expected"].as_u64().map(|value| value as u32);
            assert_eq!(crate::inferences::conversion::problem(&document).parts[0].minimum_grade, expected);
        }
        for value in ["-1", "1.5", "4294967296", "x"] {
            assert!(changed_part(part.clone(), "minimumGrade", value).is_err());
        }
    }

    #[test]
    fn stock_holes_and_zones_reach_solver() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/stock-geometry.json")).unwrap();
        let Nest2dMutation::CreateStock(create) = new_stock("sheet".into(), None, 100.0, 100.0, 1, 0.0).unwrap() else { panic!("stock") };
        let stock = changed_stock(create.stock, "holes", &fixture["holes"].to_string()).unwrap();
        let stock = changed_stock(stock, "zones", &fixture["zones"].to_string()).unwrap();
        let problem = crate::inferences::conversion::problem(&Nest2dSnapshot { stock: vec![stock.clone()], ..Default::default() });
        assert_eq!((problem.stock[0].holes.len(), problem.stock[0].defects.len(), problem.stock[0].zones.len()), (1, 1, 1));
        assert!(changed_stock(stock.clone(), "holes", "invalid").is_err());
        assert!(changed_stock(stock, "zones", "{}").is_err());
    }

    #[test]
    fn remnant_edits_reach_solver_stock() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/stock-remnant.json")).unwrap();
        let Nest2dMutation::CreateStock(create) = new_stock("sheet".into(), None, 100.0, 100.0, 1, 0.0).unwrap() else { panic!("stock") };
        let mut stock = create.stock;
        for case in fixture["cases"].as_array().unwrap() {
            stock = changed_stock(stock, "remnant", case["value"].as_str().unwrap()).unwrap();
            let document = Nest2dSnapshot { stock: vec![stock.clone()], ..Default::default() };
            assert_eq!(crate::inferences::conversion::problem(&document).stock[0].remnant, case["expected"].as_bool().unwrap());
        }
        assert!(changed_stock(stock, "remnant", "invalid").is_err());
    }

    #[test]
    fn grain_directions_can_be_set_and_cleared() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/grain-directions.json")).unwrap();
        let Nest2dMutation::CreatePart(part) = new_part("part".into(), None, 10.0, 10.0, 1).unwrap() else { panic!("part") };
        let Nest2dMutation::CreateStock(stock) = new_stock("sheet".into(), None, 100.0, 100.0, 1, 0.0).unwrap() else { panic!("stock") };
        let part = changed_part(part.part, "grainDegrees", fixture["part"].as_str().unwrap()).unwrap();
        let stock = changed_stock(stock.stock, "grainDegrees", fixture["stock"].as_str().unwrap()).unwrap();
        assert_eq!(operations::resting_angle(&part, &stock), fixture["angle"].as_f64().unwrap());
        assert_eq!(changed_part(part.clone(), "grainDegrees", "").unwrap().grain_degrees, None);
        assert_eq!(changed_stock(stock.clone(), "grainDegrees", "").unwrap().grain_degrees, None);
        assert!(changed_part(part, "grainDegrees", "NaN").is_err());
        assert!(changed_stock(stock, "grainDegrees", "NaN").is_err());
    }

    #[test]
    fn stock_margin_edits_preserve_other_edges() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/stock-margin.json")).unwrap();
        let Nest2dMutation::CreateStock(create) = new_stock("sheet".into(), None, 100.0, 100.0, 1, 0.0).unwrap() else { panic!("stock") };
        for case in fixture["cases"].as_array().unwrap() {
            let mut stock = create.stock.clone();
            let initial = case["before"].as_array().unwrap();
            stock.margin = Nest2dMargin { left: initial[0].as_f64().unwrap(), right: initial[1].as_f64().unwrap(), top: initial[2].as_f64().unwrap(), bottom: initial[3].as_f64().unwrap() };
            let stock = changed_stock(stock, case["field"].as_str().unwrap(), case["value"].as_str().unwrap()).unwrap();
            let expected = case["after"].as_array().unwrap();
            assert_eq!([stock.margin.left, stock.margin.right, stock.margin.top, stock.margin.bottom], std::array::from_fn(|i| expected[i].as_f64().unwrap()));
        }
    }

    #[test]
    fn stock_restrictions_survive_target_deletion_and_undo() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/stock-eligibility.json")).unwrap();
        let id = fixture["part"].as_str().unwrap();
        let Nest2dMutation::CreatePart(create) = new_part(id.into(), None, 10.0, 10.0, 1).unwrap() else { panic!("part") };
        let cases = fixture["cases"].as_array().unwrap();
        let stocks: Vec<_> = cases[0]["stocks"].as_array().unwrap().iter().map(|value| {
            let Nest2dMutation::CreateStock(create) = new_stock(value.as_str().unwrap().into(), None, 100.0, 100.0, 1, 0.0).unwrap() else { panic!("stock") };
            create.stock
        }).collect();
        let mut document = Nest2dSnapshot { parts: vec![create.part], stock: stocks, ..Default::default() };
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        let edit = |document: &Nest2dSnapshot, value: String| dispatch(
            &Nest2dEditorCommand::ChangePart { id: id.into(), field: "allowedStockIds".into(), value, expected_value: None },
            &Session { document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: None, locale: None },
        );
        let value = fixture["configured"].to_string();
        let mut outcome = edit(&document, value.clone()).unwrap();
        let change = outcome.emit.artifact_mutations.remove(0);
        document = protocol::apply_mutation(&document, &change).unwrap().0;
        assert!(edit(&document, serde_json::json!([fixture["unknown"]]).to_string()).is_err());
        assert!(edit(&document, r#"["preferred","preferred"]"#.into()).is_err());
        let target = fixture["configured"][0].as_str().unwrap();
        let delete = Nest2dMutation::DeleteStock(DeleteStock { id: target.into(), expected: None, expected_placements: None });
        let inverse = protocol::ColdMutation::inverse(&delete, &document).unwrap();
        let removed = protocol::apply_mutation(&document, &delete).unwrap().0;
        assert_eq!(removed.parts[0].allowed_stock_ids, document.parts[0].allowed_stock_ids);
        let restored = inverse.iter().fold(removed.clone(), |state, op| protocol::apply_mutation(&state, op).unwrap().0);
        assert_eq!(restored, document);
        for (case, state) in cases.iter().zip([&document, &removed, &restored]) {
            let compiled = crate::inferences::conversion::problem(state);
            let accepted: Vec<_> = state.stock.iter().enumerate()
                .filter(|(index, _)| compiled.parts[0].allows_stock(*index as u32))
                .map(|(_, row)| row.id.as_str()).collect();
            assert_eq!(serde_json::json!(accepted), case["eligible"]);
            for sheet in scene::sheets(state) {
                let allowed = compiled.parts[0].allows_stock(sheet.stock as u32);
                assert_eq!(operations::place_part_on_sheet(state, &sheet, id, [10.0, 10.0], false, false).is_some(), allowed);
            }
        }
        let clear = edit(&removed, "[]".into()).unwrap();
        let cleared = protocol::apply_mutation(&removed, &clear.emit.artifact_mutations[0]).unwrap().0;
        assert!(crate::inferences::conversion::problem(&cleared).parts[0].allows_stock(0));
    }

    #[test]
    fn rectangular_stock_resize_previews_commits_and_cancels() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/stock-resize.json")).unwrap();
        let width = fixture["width"].as_f64().unwrap();
        let height = fixture["height"].as_f64().unwrap();
        let Nest2dMutation::CreateStock(create) = new_stock("sheet".into(), None, width, height, 1, 0.0).unwrap() else { panic!() };
        let document = Nest2dSnapshot { stock: vec![create.stock], ..Default::default() };
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        let selection = vec!["stock:sheet".into()];
        let inspector = Session { document: &document, config: &config, transient: &transient, selection: &selection, held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: None, locale: Some(Locale::En) };
        let outcome = dispatch(&Nest2dEditorCommand::ChangeStock { id: "sheet".into(), field: "width".into(), value: "120".into(), expected_value: None }, &inspector).unwrap();
        assert!(matches!(outcome.emit.artifact_mutations.as_slice(), [Nest2dMutation::ResizeStock(_)]));
        let session = Session { document: &document, config: &config, transient: &transient, selection: &selection, held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: None, locale: Some(Locale::En) };
        let projection = session.projection();
        let origin = [width, height];
        let pressed = pressed(&session, &projection, projection.fit.canvas(origin), false, false);
        let [Nest2dTransientMutation::SetGesture(gesture)] = pressed.transient.as_slice() else { panic!() };
        let target = [width + fixture["delta"][0].as_f64().unwrap(), height + fixture["delta"][1].as_f64().unwrap()];
        let mut concurrent = document.clone();
        concurrent.stock[0].cost = 42.0;
        let edited = stock_resize(&concurrent, &gesture.drag_keys, &gesture.drag_linear_base, origin, target).unwrap();
        let Nest2dStockOutline::Rectangle(size) = &edited.stock[0].outline else { panic!() };
        assert_eq!([size.width, size.height], [fixture["expected"][0].as_f64().unwrap(), fixture["expected"][1].as_f64().unwrap()]);
        assert_eq!(edited.stock[0].cost, 42.0);
        assert!(stock_resize(&document, &gesture.drag_keys, &gesture.drag_linear_base, origin, [-1.0, -1.0]).is_none());
        let held = Nest2dTransient { drag_keys: gesture.drag_keys.clone(), drag_linear_base: gesture.drag_linear_base.clone(), drag_linear_distances: gesture.drag_linear_distances.clone(), drag_from: gesture.drag_from.clone(), ..Default::default() };
        let live = Session { transient: &held, ..session };
        assert_eq!(released(&live, projection.fit.canvas(target), false).unwrap().emit.artifact_mutations.len(), 1);
        assert!(released(&live, projection.fit.canvas(target), true).unwrap().emit.artifact_mutations.is_empty());
        concurrent.stock[0].outline = Nest2dStockOutline::Rectangle(Nest2dRectangle { width: 90.0, height });
        assert!(stock_resize(&concurrent, &gesture.drag_keys, &gesture.drag_linear_base, origin, target).is_none());

        let axis_origin = scene::stock_handles(&projection.sheets[0]).into_iter().find(|(axis, _)| *axis == "x").unwrap().1;
        let press = pressed(&session, &projection, projection.fit.canvas(axis_origin), false, false);
        let [Nest2dTransientMutation::SetGesture(axis)] = press.transient.as_slice() else { panic!("expected width grab") };
        assert_eq!(axis.drag_keys, ["stock-resize:x:sheet"]);
        let axis_held = Nest2dTransient {
            drag_keys: axis.drag_keys.clone(), drag_linear_base: axis.drag_linear_base.clone(),
            drag_from: axis.drag_from.clone(), ..Default::default()
        };
        let peer_height = fixture["peerHeight"].as_f64().unwrap();
        concurrent.stock[0].outline = Nest2dStockOutline::Rectangle(Nest2dRectangle { width, height: peer_height });
        let rebound = Session { document: &concurrent, transient: &axis_held, nest_run: Some(tools::nest::RunKind::Nest), ..session };
        let axis_target = rebound.projection().fit.canvas([target[0], axis_origin[1]]);
        let result = released(&rebound, axis_target, false).unwrap();
        let [mutation] = result.emit.artifact_mutations.as_slice() else { panic!("expected guarded width drag") };
        let next = protocol::apply_mutation(&concurrent, mutation).unwrap().0;
        let Nest2dStockOutline::Rectangle(size) = &next.stock[0].outline else { panic!("expected rectangle") };
        assert!((size.width - target[0]).abs() < 1e-7);
        assert_eq!(size.height, peer_height);
    }

    #[test]
    fn keyboard_moves_selected_curve_target() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linear-keyboard-target.json")).unwrap();
        let points = |key| fixture[key].as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()]).collect::<Vec<_>>();
        let plan = Nest2dLinearSnapshot { priority: Default::default(), curve: points("curve"), elements: Vec::new(), gap: 0. };
        let document = Nest2dSnapshot { rules: Nest2dRules { linear: Some(plan.clone()), ..Default::default() }, ..Default::default() };
        let config = Nest2dConfig::default(); let transient = Nest2dTransient::default(); let selection = vec!["linear:target".into()];
        let session = Session { document: &document, config: &config, transient: &transient, selection: &selection, held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: Some("window"), locale: Some(Locale::En) };
        let delta = &fixture["delta"];
        let edits = move_linear(&session, &selection, [delta[0].as_f64().unwrap(), delta[1].as_f64().unwrap()]);
        let [Nest2dMutation::ChangeLinear(change)] = edits.as_slice() else { panic!("expected target edit") };
        assert_eq!(change.expected, plan); assert_eq!(change.replacement.curve, points("expected"));
        let nudged = dispatch(&Nest2dEditorCommand::Nudge { direction: "right".into(), far: false }, &session).unwrap();
        let [Nest2dMutation::ChangeLinear(change)] = nudged.emit.artifact_mutations.as_slice() else { panic!("expected nudge") };
        assert_eq!(change.replacement.curve[0], [plan.curve[0][0] + operations::NUDGE_MM[0], plan.curve[0][1]]);
        assert!(move_linear(&session, &selection, [f64::INFINITY, 0.]).is_empty());
        assert!(move_linear(&session, &["linear:target".into(), "linear:copy:beam#0".into()], [1., 0.]).is_empty());
        let active = Session { nest_run: Some(tools::nest::RunKind::Nest), ..session };
        let points_text = operations::linear::curve_points_text;
        let command = |expected| Nest2dEditorCommand::ChangeRules { field: "linearCurve".into(), value: points_text(&points("expected")), expected_value: Some(expected) };
        let edit = dispatch(&command(points_text(&plan.curve)), &active).unwrap();
        let [Nest2dMutation::SetLinearCurve(edit)] = edit.emit.artifact_mutations.as_slice() else { panic!("expected a compact target edit") };
        assert_eq!(edit.plan_after(&plan).unwrap().curve, points("expected"));
        assert!(dispatch(&command("0,0;1,0".into()), &active).is_err());
    }

    #[test]
    fn dragging_a_target_vertex_previews_resolves_and_rejects_invalid_geometry() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linear-target-drag.json")).unwrap();
        let point = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
        let curve: Vec<_> = fixture["curve"].as_array().unwrap().iter().map(point).collect();
        let elements = fixture["elements"].as_array().unwrap().iter().enumerate().map(|(copy, size)| Nest2dLinearElement {
            part_id: "beam".into(), copy: copy as u32, start: [0.0, 0.0], end: [size.as_f64().unwrap(), 0.0], pinned_distance: None,
        }).collect();
        let document = Nest2dSnapshot { rules: Nest2dRules { linear: Some(Nest2dLinearSnapshot { priority: Default::default(), curve: curve.clone(), elements, gap: 0.0 }), ..Default::default() }, ..Default::default() };
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        let selection = vec!["linear:target".into()];
        let session = Session { document: &document, config: &config, transient: &transient, selection: &selection, held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: Some("window"), locale: Some(Locale::En) };
        let projection = session.projection();
        let vertex = fixture["vertex"].as_u64().unwrap() as usize;
        let origin = curve[vertex];
        let pressed = pressed(&session, &projection, projection.fit.canvas(origin), false, false);
        let [Nest2dTransientMutation::SetGesture(gesture)] = pressed.transient.as_slice() else { panic!("expected vertex gesture") };
        assert_eq!(gesture.drag_keys, [format!("linear:vertex:{vertex}")]);
        let target = |kind: &str| { let delta = point(&fixture[kind]); [origin[0] + delta[0], origin[1] + delta[1]] };
        let edited = linear_drag(document.rules.linear.as_ref().unwrap(), &gesture.drag_keys, &gesture.drag_linear_distances, origin, target("move")).unwrap();
        let plan = &edited;
        assert_eq!(plan.curve, fixture["expectedCurve"].as_array().unwrap().iter().map(point).collect::<Vec<_>>());
        let count = |document: &Nest2dSnapshot| crate::inferences::linear::preview(document.rules.linear.as_ref().unwrap()).unwrap().placements.len();
        assert_eq!(count(&document), fixture["initialPlaced"].as_u64().unwrap() as usize);
        assert_eq!(crate::inferences::linear::preview(&edited).unwrap().placements.len(), fixture["finalPlaced"].as_u64().unwrap() as usize);
        assert!(linear_drag(document.rules.linear.as_ref().unwrap(), &gesture.drag_keys, &gesture.drag_linear_distances, origin, target("collapse")).is_none());
        let held = Nest2dTransient { drag_keys: gesture.drag_keys.clone(), drag_linear_base: gesture.drag_linear_base.clone(), drag_linear_distances: gesture.drag_linear_distances.clone(), drag_from: gesture.drag_from.clone(), ..Default::default() };
        let live = Session { transient: &held, ..session };
        let drop = projection.fit.canvas(target("move"));
        assert_eq!(released(&live, drop, false).unwrap().emit.artifact_mutations.len(), 1);
        assert!(released(&live, drop, true).unwrap().emit.artifact_mutations.is_empty());
        let mut covered = document.clone();
        let plan = covered.rules.linear.as_mut().unwrap();
        plan.curve = fixture["coveredCurve"].as_array().unwrap().iter().map(point).collect();
        plan.elements.truncate(1);
        plan.elements[0].end = plan.curve[1];
        let frame = crate::inferences::linear::preview(plan).unwrap();
        let entering = Session { document: &covered, selection: &[], linear: Some(&frame), linear_provisional: true, ..session };
        let projection = entering.projection();
        let [x, y] = projection.fit.canvas(curve[0]);
        let grip = [x, y + fixture["gripOffset"].as_f64().unwrap()];
        let response = super::pressed(&entering, &projection, grip, false, false);
        assert_eq!(response.emit.effects.len(), 1);
        let [Nest2dTransientMutation::SetGesture(grip)] = response.transient.as_slice() else { panic!("expected target grip gesture") };
        assert_eq!(grip.drag_keys, ["linear:vertex:0"]);
    }

    #[test]
    fn whole_curve_drag_uses_the_retained_target_and_preserves_distances() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linear-target-translate.json")).unwrap();
        let point = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
        let original = &fixture["original"];
        let whole = &fixture["cases"][0];
        let curve = original["curve"].as_array().unwrap().iter().map(point).collect();
        let gap = original["gap"].as_f64().unwrap();
        let pin = original["elements"][0]["pin"].as_f64().unwrap();
        let elements = [Some(pin), None].into_iter().enumerate().map(|(copy, pinned_distance)| Nest2dLinearElement {
            part_id: "beam".into(), copy: copy as u32, start: [0., 0.], end: [10., 0.], pinned_distance,
        }).collect();
        let plan = Nest2dLinearSnapshot { priority: Default::default(), curve, elements, gap };
        let document = Nest2dSnapshot { rules: Nest2dRules { linear: Some(plan), ..Default::default() }, ..Default::default() };
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: Some(tools::nest::RunKind::Nest), window_id: Some("window"), locale: Some(Locale::En) };
        let projection = session.projection();
        let first = point(&original["curve"][0]);
        let [x, y] = projection.fit.canvas(first);
        let at = [x, y + 18.0];
        assert!(moved(&session, at).presence.iter().any(|entry| matches!(entry, Nest2dPresenceMutation::SetPointer { hovered, .. } if hovered == "linear:target")));
        let response = pressed(&session, &projection, at, false, false);
        assert!(matches!(response.presence.as_slice(), [Nest2dPresenceMutation::SetHeld { keys }] if keys == &["linear:target"]));
        let [Nest2dTransientMutation::SetGesture(gesture)] = response.transient.as_slice() else { panic!("expected target translation gesture") };
        assert_eq!(gesture.drag_keys, ["linear:target"]);
        let [ax, ay] = point(&whole["from"]);
        let [bx, by] = point(&whole["to"]);
        let [dx, dy] = [bx - ax, by - ay];
        let drop = [at[0] + dx * projection.fit.scale, at[1] - dy * projection.fit.scale];
        let held = Nest2dTransient { drag_keys: gesture.drag_keys.clone(), drag_linear_base: gesture.drag_linear_base.clone(), drag_from: gesture.drag_from.clone(), ..Default::default() };
        let live = Session { transient: &held, ..session };
        let release = released(&live, drop, false).unwrap();
        let [Nest2dMutation::ChangeLinear(change)] = release.emit.artifact_mutations.as_slice() else { panic!("expected guarded linear edit") };
        let expected = whole["expected"].as_array().unwrap().iter().map(point).collect::<Vec<_>>();
        assert_eq!(change.replacement.curve.len(), expected.len());
        for ([x, y], [want_x, want_y]) in change.replacement.curve.iter().zip(expected) {
            assert!((x - want_x).abs() < 1e-8 && (y - want_y).abs() < 1e-8);
        }
        assert_eq!(change.replacement.gap, gap);
        assert_eq!(change.replacement.elements, change.expected.elements);
        assert!(released(&live, drop, true).unwrap().emit.artifact_mutations.is_empty());
        let mut peer = document.clone();
        peer.rules.linear.as_mut().unwrap().gap = gap + 1.;
        let peer_live = Session { document: &peer, ..live };
        let current = released(&peer_live, drop, false).unwrap();
        let [Nest2dMutation::ChangeLinear(change)] = current.emit.artifact_mutations.as_slice() else { panic!("expected concurrent gap preserved") };
        assert_eq!(change.replacement.gap, gap + 1.);
        peer.rules.linear.as_mut().unwrap().curve[1][0] += 1.;
        assert!(released(&Session { document: &peer, ..live }, drop, false).unwrap().emit.artifact_mutations.is_empty());
    }

    #[test]
    fn repeated_sheet_fill_is_refused_without_an_edit_or_new_run() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/sheet-fill-repeat.json")).unwrap();
        let document = Nest2dSnapshot::default();
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: Some(tools::nest::RunKind::SheetFill), window_id: Some("window"), locale: Some(locale) };
            let fault = match dispatch(&Nest2dEditorCommand::FillRemaining, &session) { Err(fault) => fault, Ok(_) => panic!("an already running fill must be reported") };
            assert_eq!(fault.code.as_str(), fixture["code"].as_str().unwrap());
            assert_eq!(fault.message, fixture[key].as_str().unwrap());
        }
    }

    #[test]
    fn curve_mode_routes_fill_and_duplicate_to_the_linear_plan() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linear-placement-actions.json")).unwrap();
        let decode = |key: &str| fixture[key].to_string();
        let policy = semio_framework_pack_json::JsonMemberPolicy::Reject;
        let curve = semio_framework_pack_json::from_json_str(&decode("curve"), policy).unwrap();
        let elements = semio_framework_pack_json::from_json_str(&decode("elements"), policy).unwrap();
        let plan = Nest2dLinearSnapshot { priority: Default::default(), curve, elements, gap: 0.0 };
        let document = Nest2dSnapshot { rules: Nest2dRules { linear: Some(plan.clone()), ..Default::default() }, ..Default::default() };
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: Some("window"), locale: Some(Locale::En) };
        for case in fixture["runCases"].as_array().unwrap() {
            let nest_run = match case["run"].as_str().unwrap() { "idle" => None, "nest" => Some(tools::nest::RunKind::Nest), "curve-fill" => Some(tools::nest::RunKind::CurveFill), _ => panic!("unknown run") };
            for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
                let session = Session { nest_run, locale: Some(locale), ..session };
                match dispatch(&Nest2dEditorCommand::FillRemaining, &session) {
                    Ok(outcome) => {
                        assert!(case["code"].is_null());
                        assert!(outcome.emit.artifact_mutations.is_empty());
                        assert_eq!(outcome.emit.effects.iter().any(|effect| matches!(effect, semio_framework::kernel::Effect::DispatchAction { action, .. } if action.as_str() == semio_framework_tool_run::TOOL_RUN_START_ACTION_ID)), case["starts"].as_bool().unwrap());
                    }
                    Err(fault) => {
                        assert!(!case["starts"].as_bool().unwrap());
                        assert_eq!(fault.code.as_str(), case["code"].as_str().unwrap());
                        assert_eq!(fault.message, case[key].as_str().unwrap());
                    }
                }
            }
        }
        let result = crate::inferences::linear::preview(&plan).unwrap();
        assert!(result.unplaced.is_empty());
        let accepted = Nest2dSnapshot {
            linear_result: Some(Nest2dStoredLinearResult { run_id: "accepted".into(), source: crate::schema::snapshot::linear_source_identity(&plan), result: (*result).clone() }),
            ..document.clone()
        };
        let outcome = dispatch(&Nest2dEditorCommand::FillRemaining, &Session { document: &accepted, ..session }).unwrap();
        assert!(outcome.emit.effects.is_empty() && outcome.emit.artifact_mutations.is_empty());
        let keys: Vec<String> = serde_json::from_value(fixture["duplicate"].clone()).unwrap();
        let outcome = dispatch(&Nest2dEditorCommand::Duplicate { keys }, &session).unwrap();
        let [Nest2dMutation::ChangeLinear(change)] = outcome.emit.artifact_mutations.as_slice() else { panic!("guarded linear inventory edit") };
        assert_eq!(change.expected, plan);
        let added = &change.replacement.elements[plan.elements.len()..];
        assert_eq!(serde_json::json!(added.iter().map(|row| row.copy).collect::<Vec<_>>()), fixture["addedCopies"]);
        assert!(added.iter().all(|row| row.pinned_distance.is_none()));
        assert_eq!(added[0].end, plan.elements[0].end);
        assert_eq!(added[1].end, plan.elements[1].end);
    }

    #[test]
    fn curve_quantity_dispatch_emits_compact_guarded_mutation() {
        let mut rules = changed_rules(Nest2dRules::default(), "linearEnabled", "true").unwrap();
        rules = changed_rules(rules, "linearElements", "beam,0,0,0,100,0").unwrap();
        rules = changed_rules(rules, "linearGroupQuantity:beam", "3").unwrap();
        let document = Nest2dSnapshot { rules, ..Default::default() };
        let config = Nest2dConfig::default(); let transient = Nest2dTransient::default();
        let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: None, locale: None };
        let command = |value: &str, expected: &str| Nest2dEditorCommand::ChangeRules { field: "linearGroupQuantity:beam".into(), value: value.into(), expected_value: Some(expected.into()) };
        let outcome = dispatch(&command("4", "3"), &session).unwrap();
        let [Nest2dMutation::SetLinearGroupQuantity(edit)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected a compact quantity event") };
        assert_eq!((edit.expected, edit.quantity), (3,4));
        let after = protocol::apply_mutation(&document, &outcome.emit.artifact_mutations[0]).unwrap().0;
        assert_eq!(after.rules.linear.unwrap().elements.len(),4);
        assert!(dispatch(&command("4", "2"), &session).is_err());
    }

    #[test]
    fn add_curve_group_uses_the_compact_command_while_nesting() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linear-inventory.json")).unwrap();
        let document = Nest2dSnapshot { rules: changed_rules(Nest2dRules::default(), "linearEnabled", "true").unwrap(), ..Default::default() };
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: &[], linear: None, linear_provisional: true, nest_run: Some(tools::nest::RunKind::Nest), window_id: Some("window"), locale: Some(Locale::En) };
        let add = |value: &str| Nest2dEditorCommand::ChangeRules { field: "linearNewGroup".into(), value: value.into(), expected_value: None };
        let outcome = dispatch(&add(""), &session).unwrap();
        let [operation @ Nest2dMutation::SetLinearGroupQuantity(edit)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected a compact event"); };
        let expected = fixture["automaticGroup"].as_str().unwrap();
        assert_eq!((edit.id.as_str(), edit.expected, edit.quantity), (expected, 0, 1));
        assert_eq!(outcome.emit.effects.len(), 1);
        let next = protocol::apply_mutation(&document, operation).unwrap().0;
        let session = Session { document: &next, ..session };
        assert!(dispatch(&add(expected), &session).is_err());
        assert!(dispatch(&add(fixture["group"].as_str().unwrap()), &session).is_ok());
    }

    #[test]
    fn linear_inventory_group_edits_are_guarded_and_keep_unplaced_selectable() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linear-inventory.json")).unwrap();
        let group = fixture["group"].as_str().unwrap();
        let rules = changed_rules(Nest2dRules::default(), "linearEnabled", "true").unwrap();
        let rules = changed_rules(rules, "linearCurve", &format!("0,0;{},0", fixture["targetLength"])).unwrap();
        let rules = changed_rules(rules, "linearElements", &format!("{group},0,0,0,100,0")).unwrap();
        let rules = changed_rules(rules, &format!("linearGroupQuantity:{group}"), &fixture["quantity"].to_string()).unwrap();
        let document = Nest2dSnapshot { rules, ..Default::default() };
        let plan = document.rules.linear.as_ref().unwrap();
        assert_eq!(crate::inferences::linear::preview(plan).unwrap().placements.len(), fixture["placed"].as_u64().unwrap() as usize);
        let id = fixture["unplaced"].as_str().unwrap().to_string();
        assert!(panels::artifact::interaction_topology(&document).domains[DOMAIN].ordered.iter().any(|node| node.id == id));
        assert_eq!(panels::inspection::inspected(&document, std::slice::from_ref(&id)), panels::inspection::Inspected::Linear { index: 2, quantity: 3 });
        let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        for locale in [Locale::En, Locale::De] {
            let view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
            let tree = panels::artifact::render(&document, &view).unwrap();
            semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(tree)).unwrap();
            let tree = panels::inspection::render(&document, std::slice::from_ref(&id), &view).unwrap();
            semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(tree)).unwrap();
        }
        let edited = changed_rules(document.rules.clone(), &format!("linearGroupEndX:{group}"), "80").unwrap();
        assert!(edited.linear.as_ref().unwrap().elements.iter().all(|element| element.end[0] == 80.0));
        assert!(matches!(operations::change_linear(&document, edited.linear).as_slice(), [Nest2dMutation::ChangeLinear(_)]));
        let reduced = changed_rules(document.rules.clone(), &format!("linearGroupQuantity:{group}"), "1").unwrap();
        assert_eq!(reduced.linear.unwrap().elements.len(), 1);
        assert!(changed_rules(document.rules.clone(), &format!("linearGroupEndX:{group}"), "0").is_err());
        assert!(changed_rules(document.rules.clone(), &format!("linearGroupQuantity:{group}"), "20001").is_err());
    }

    #[test]
    fn curve_quantity_preserves_sparse_copy_pins_when_reduced_and_grown() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linear-sparse-quantity.json")).unwrap();
        let group = fixture["group"].as_str().unwrap();
        let mut rules = changed_rules(Nest2dRules::default(), "linearEnabled", "true").unwrap();
        let plan = rules.linear.as_mut().unwrap();
        for row in fixture["initial"].as_array().unwrap() {
            plan.elements.push(Nest2dLinearElement { part_id: group.into(), copy: row["copy"].as_u64().unwrap() as u32, start: [0.0, 0.0], end: [100.0, 0.0], pinned_distance: row["pin"].as_f64() });
        }
        for step in fixture["steps"].as_array().unwrap() {
            let document = Nest2dSnapshot { rules: rules.clone(), ..Default::default() };
            rules = changed_rules(rules, &format!("linearGroupQuantity:{group}"), &step["quantity"].to_string()).unwrap();
            let changes = operations::change_linear(&document, rules.linear.clone());
            let [Nest2dMutation::ChangeLinear(change)] = changes.as_slice() else { panic!("expected guarded Curve edit") };
            assert_eq!(change.expected, *document.rules.linear.as_ref().unwrap());
            assert_eq!(change.replacement, *rules.linear.as_ref().unwrap());
            let mut actual: Vec<_> = rules.linear.as_ref().unwrap().elements.iter().map(|element| (element.copy, element.pinned_distance)).collect();
            actual.sort_by_key(|row| row.0);
            let expected: Vec<_> = step["expected"].as_array().unwrap().iter().map(|row| (row["copy"].as_u64().unwrap() as u32, row["pin"].as_f64())).collect();
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn edits_linear_rules_through_the_existing_document_command() {
        let rules = changed_rules(Nest2dRules::default(), "linearEnabled", "true").unwrap();
        let rules = changed_rules(rules, "linearCurve", "0,0;4,0;4,6").unwrap();
        let rules = changed_rules(rules, "linearElements", "beam,0,0,0,3,0;beam,1,0,0,2,0").unwrap();
        let linear = rules.linear.as_ref().unwrap();
        let result = crate::inferences::linear::solve(linear, &mut || false).unwrap().unwrap();
        assert_eq!(result.placements.len(), 2);
        assert_eq!(result.placements[1].distance, 5.0);
        assert!(changed_rules(rules, "linearCurve", "0,0;0,0").is_err());
    }
    #[test]
    fn changing_curve_priority_emits_one_guarded_document_event() {
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        let mut document = crate::examples::curved_rails::document();
        document.rules.linear.as_mut().unwrap().priority = Nest2dLinearPriority::Input;
        let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: None, locale: Some(Locale::En) };
        let command = |value: &str| Nest2dEditorCommand::ChangeRules { field: "linearPriority".into(), value: value.into(), expected_value: None };
        let result = dispatch(&command("ShortestFirst"), &session).unwrap();
        let [Nest2dMutation::ChangeLinear(change)] = result.emit.artifact_mutations.as_slice() else { panic!("expected exactly one guarded Curve edit") };
        let plan = document.rules.linear.as_ref().unwrap();
        assert_eq!(&change.expected, plan);
        assert_eq!(change.replacement, Nest2dLinearSnapshot { priority: Nest2dLinearPriority::ShortestFirst, ..plan.clone() });
        assert!(dispatch(&command("Unknown"), &session).is_err());
    }

    #[test]
    fn group_gesture_preserves_unrelated_changes_and_rejects_conflicts() {
        let rules = changed_rules(Nest2dRules::default(), "linearEnabled", "true").unwrap();
        let rules = changed_rules(rules, "linearCurve", "0,0;20,0").unwrap();
        let rules = changed_rules(rules, "linearElements", "beam,0,0,0,2,0;beam,1,0,0,2,0").unwrap();
        let rules = changed_rules(rules, "linearGap", "1").unwrap();
        let document = Nest2dSnapshot { rules, ..Nest2dSnapshot::default() };
        let config = Nest2dConfig::default();
        let empty = Nest2dTransient::default();
        let selection = vec!["linear:copy:beam#0".to_string(), "linear:copy:beam#1".to_string()];
        let session = Session { document: &document, config: &config, transient: &empty, selection: &selection, held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: Some("window"), locale: Some(Locale::En) };
        let fit = session.projection().fit;
        let press = pressed(&session, &session.projection(), fit.canvas([1.0, 0.0]), false, false);
        assert_eq!(press.presence, vec![Nest2dPresenceMutation::SetHeld { keys: selection.clone() }]);
        let [Nest2dTransientMutation::SetGesture(gesture), ..] = press.transient.as_slice() else { panic!("expected gesture") };
        let held = Nest2dTransient { drag_keys: gesture.drag_keys.clone(), drag_linear_base: gesture.drag_linear_base.clone(), drag_linear_distances: gesture.drag_linear_distances.clone(), drag_from: gesture.drag_from.clone(), drag_to: gesture.drag_to.clone(), ..Default::default() };
        let live = Session { transient: &held, ..session };
        let point = fit.canvas([6.0, 0.0]);
        assert_eq!(released(&live, point, false).unwrap().emit.artifact_mutations.len(), 1);
        let cancelled = released(&live, point, true).unwrap();
        assert!(cancelled.emit.artifact_mutations.is_empty());
        assert_eq!(cancelled.presence, vec![Nest2dPresenceMutation::SetHeld { keys: Vec::new() }]);
        let mut changed = document.clone();
        changed.rules.linear.as_mut().unwrap().gap = 0.5;
        let stale = Session { document: &changed, ..live };
        let rebased = released(&stale, point, false).unwrap();
        let [Nest2dMutation::ChangeLinear(edit)] = rebased.emit.artifact_mutations.as_slice() else { panic!("expected rebased edit") };
        assert_eq!(edit.replacement.gap, 0.5);
        changed.rules.linear.as_mut().unwrap().elements[0].pinned_distance = Some(2.0);
        let conflict = Session { document: &changed, ..live };
        assert!(released(&conflict, point, false).unwrap().emit.artifact_mutations.is_empty());
    }

    #[test]
    fn group_drag_preserves_offsets_and_rejects_the_whole_move() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linear-group.json")).unwrap();
        let rules = changed_rules(Nest2dRules::default(), "linearEnabled", "true").unwrap();
        let rules = changed_rules(rules, "linearCurve", "0,0;20,0;20,20").unwrap();
        let rules = changed_rules(rules, "linearElements", "beam,0,0,0,2,0;beam,1,0,0,2,0").unwrap();
        let document = Nest2dSnapshot { rules, ..Nest2dSnapshot::default() };
        let initial = crate::inferences::linear::preview(document.rules.linear.as_ref().unwrap()).unwrap();
        let distances: Vec<_> = initial.placements.iter().map(|row| row.distance).collect();
        assert_eq!(distances, fixture["initialDistances"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>());
        let ids = vec!["linear:copy:beam#0".to_string(), "linear:copy:beam#1".to_string()];
        let moved = linear_drag(document.rules.linear.as_ref().unwrap(), &ids, &distances, [0.0, 0.0], [fixture["shift"].as_f64().unwrap(), 0.0]).unwrap();
        let elements = &moved.elements;
        assert_eq!(elements[0].pinned_distance, fixture["expectedDistances"][0].as_f64());
        assert_eq!(elements[1].pinned_distance, fixture["expectedDistances"][1].as_f64());
        assert!(matches!(operations::change_linear(&document, Some(moved)).as_slice(), [Nest2dMutation::ChangeLinear(_)]));
        assert!(linear_drag(document.rules.linear.as_ref().unwrap(), &ids, &distances, [0.0, 0.0], [fixture["invalidShift"].as_f64().unwrap(), 0.0]).is_none());
        assert!(linear_drag(document.rules.linear.as_ref().unwrap(), &[ids[0].clone(), "linear:copy:missing#0".into()], &distances, [0.0, 0.0], [5.0, 0.0]).is_none());
        assert!(document.rules.linear.as_ref().unwrap().elements.iter().all(|e| e.pinned_distance.is_none()));
    }

    #[test]
    fn drag_commits_one_rules_change_and_rejects_bends() {
        let rules = changed_rules(Nest2dRules::default(), "linearEnabled", "true").unwrap();
        let rules = changed_rules(rules, "linearCurve", "0,0;20,0;20,20").unwrap();
        let rules = changed_rules(rules, "linearElements", "beam,0,0,0,2,0").unwrap();
        let document = Nest2dSnapshot { rules, ..Nest2dSnapshot::default() };
        let ids = vec!["linear:copy:beam#0".to_string()];
        let distances = [1.0];
        let moved = linear_drag(document.rules.linear.as_ref().unwrap(), &ids, &distances, [0.0, 0.0], [5.0, 0.0]).unwrap();
        assert_eq!(moved.elements[0].pinned_distance, Some(6.0));
        assert!(matches!(operations::change_linear(&document, Some(moved)).as_slice(), [Nest2dMutation::ChangeLinear(_)]));
        assert!(linear_drag(document.rules.linear.as_ref().unwrap(), &ids, &distances, [0.0, 0.0], [19.0, 0.0]).is_none());
        assert_eq!(document.rules.linear.as_ref().unwrap().elements[0].pinned_distance, None);
    }

    #[test]
    fn linear_interaction_uses_only_the_displayed_frame_and_freezes_the_grab_distance() {
        use crate::inferences::linear::Nest2dLinearPlacement;
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linear-live-interaction.json")).unwrap();
        let number = |name: &str| fixture[name].as_f64().unwrap();
        let point = |name: &str| [fixture[name][0].as_f64().unwrap(), fixture[name][1].as_f64().unwrap()];
        let part_id = fixture["partId"].as_str().unwrap();
        let copy = fixture["visibleCopy"].as_u64().unwrap() as u32;
        let waiting = fixture["waitingCopy"].as_u64().unwrap() as u32;
        let rules = changed_rules(Nest2dRules::default(), "linearEnabled", "true").unwrap();
        let curve = fixture["curve"].as_array().unwrap().iter().map(|xy| format!("{},{}", xy[0], xy[1])).collect::<Vec<_>>().join(";");
        let rules = changed_rules(rules, "linearCurve", &curve).unwrap();
        let length = number("length");
        let elements = format!("{part_id},{copy},0,0,{length},0;{part_id},{waiting},0,0,{length},0");
        let rules = changed_rules(rules, "linearElements", &elements).unwrap();
        let document = Nest2dSnapshot { rules, ..Default::default() };
        let row = |distance| Nest2dLinearPlacement { instance: Nest2dInstanceKey { part_id: part_id.into(), copy }, distance, translation: [distance - length / 2.0, 0.0], angle: 0.0 };
        let frame = Nest2dLinearResult { placements: vec![row(number("publishedDistance"))], unplaced: Vec::new() };
        let newer = Nest2dLinearResult { placements: vec![row(number("newerDistance"))], unplaced: Vec::new() };
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: &[], linear: Some(&frame), linear_provisional: false, nest_run: None, window_id: Some("window"), locale: Some(Locale::En) };
        let projection = session.projection();
        assert_eq!(scene::linear_hit(&document, Some(&frame), point("invisibleHit"), 0.1).as_deref(), Some("linear:target"));
        let keys = vec![scene::interaction::linear_id(part_id, copy)];
        let provisional = Session { linear_provisional: true, ..session };
        let report = Nest2dEditorCommand::ExportReport { format: "json".into(), language: "en".into() };
        assert!(dispatch(&report, &provisional).is_err());
        let retarget = &fixture["retarget"];
        let current_curve: Vec<[f64; 2]> = serde_json::from_value(retarget["curve"].clone()).unwrap();
        let drop_point: [f64; 2] = serde_json::from_value(retarget["drop"].clone()).unwrap();
        let mut retargeted = document.clone();
        retargeted.rules.linear.as_mut().unwrap().curve = current_curve;
        let before_ready = Session { document: &retargeted, ..provisional };
        let current_projection = before_ready.projection();
        let press = pressed(&before_ready, &current_projection, current_projection.fit.canvas([number("publishedDistance"), 0.0]), false, false);
        let [Nest2dTransientMutation::SetGesture(grab), ..] = press.transient.as_slice() else { panic!("expected a retained-frame grab"); };
        assert_eq!(grab.drag_keys, keys);
        assert!(staged_tolerance(&grab.drag_linear_distances).is_some());
        let held = Nest2dTransient { drag_keys: grab.drag_keys.clone(), drag_linear_base: grab.drag_linear_base.clone(), drag_linear_distances: grab.drag_linear_distances.clone(), drag_from: grab.drag_from.clone(), ..Default::default() };
        let outcome = released(&Session { transient: &held, ..before_ready }, current_projection.fit.canvas(drop_point), false).unwrap();
        let [Nest2dMutation::SetLinearPins(change)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected a drop on the current curve"); };
        let actual = change.changes[0].replacement.unwrap();
        assert!((actual - retarget["expectedDistance"].as_f64().unwrap()).abs() < 1e-9);
        assert_eq!(change.changes[0].expected, retargeted.rules.linear.as_ref().unwrap().elements[0]);
        assert!(dispatch(&Nest2dEditorCommand::Pin { keys: keys.clone() }, &before_ready).unwrap().emit.artifact_mutations.is_empty());
        let mut pinned_document = retargeted.clone();
        pinned_document.rules.linear.as_mut().unwrap().elements[0].pinned_distance = Some(actual);
        let pin_config = Nest2dConfig { active_tool: tools::pin::TOOL_ID.into(), ..Default::default() };
        let pin_tool = Session { document: &pinned_document, config: &pin_config, ..before_ready };
        let pinned_projection = pin_tool.projection();
        let pointer_up = Nest2dEditorCommand::CanvasPointerUp { x: 0.0, y: 0.0, cancelled: false };
        let run = tools::nest::Nest2dRunView { retained_linear: Some(frame.clone()), linear_provisional: true, phase: "preparing".into(), ..Default::default() };
        let pin_tool = Session { linear: linear_command_preview(&run, &pointer_up), ..pin_tool };
        let outcome = released(&pin_tool, pinned_projection.fit.canvas([number("publishedDistance"), 0.0]), false).unwrap();
        let [Nest2dMutation::SetLinearPins(change)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected to unpin the displayed copy"); };
        assert_eq!((change.changes[0].expected.copy, change.changes[0].replacement), (copy, None));
        let mut staged_document = pinned_document.clone();
        staged_document.rules.linear.as_mut().unwrap().elements[1].pinned_distance = Some(actual + length);
        let staged_tool = Session { document: &staged_document, ..pin_tool };
        let staged_point: [f64; 2] = serde_json::from_value(retarget["waitingMarker"].clone()).unwrap();
        let point = staged_tool.projection().fit.canvas(staged_point);
        let outcome = released(&staged_tool, point, false).unwrap();
        let [Nest2dMutation::SetLinearPins(change)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected to unpin the staged copy"); };
        assert_eq!(change.changes.len(), 1);
        assert_eq!((change.changes[0].expected.copy, change.changes[0].replacement), (waiting, None));
        assert!(released(&staged_tool, point, true).unwrap().emit.artifact_mutations.is_empty());
        let pinned = dispatch(&Nest2dEditorCommand::Pin { keys: keys.clone() }, &session).unwrap();
        let [Nest2dMutation::SetLinearPins(pin)] = pinned.emit.artifact_mutations.as_slice() else { panic!("expected a linear pin"); };
        assert_eq!((pin.changes[0].expected.copy, pin.changes[0].replacement), (copy, Some(number("publishedDistance"))));
        let press = pressed(&session, &projection, projection.fit.canvas([number("publishedDistance"), 0.0]), false, false);
        let [Nest2dTransientMutation::SetGesture(grab), ..] = press.transient.as_slice() else { panic!("expected a grab"); };
        assert_eq!(grab.drag_keys, keys);
        assert_eq!(grab.drag_linear_distances, vec![number("publishedDistance")]);
        let transient = Nest2dTransient { drag_keys: grab.drag_keys.clone(), drag_linear_base: grab.drag_linear_base.clone(), drag_linear_distances: grab.drag_linear_distances.clone(), drag_from: grab.drag_from.clone(), ..Default::default() };
        let session = Session { transient: &transient, linear: Some(&newer), ..session };
        let outcome = released(&session, projection.fit.canvas(point("dragTo")), false).unwrap();
        let [Nest2dMutation::SetLinearPins(change)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected a linear move"); };
        let plan = change.plan_after(document.rules.linear.as_ref().unwrap()).unwrap();
        assert_eq!(plan.elements[0].pinned_distance, Some(number("expectedDistance")));
        let prepared = semio_s_plugin_nest_engine::linear::PreparedCurve::new(plan.curve.iter().map(|&[x, y]| semio_s_plugin_nest_engine::linear::Point { x, y }).collect()).unwrap();
        let expected = row(number("expectedDistance"));
        assert_eq!(scene::linear_pose_at(&prepared, &plan.elements[0], expected.distance), Some((expected.angle, expected.translation)));
        assert_eq!(newer.placements[0].distance, number("newerDistance"));
    }

    #[test]
    fn staged_copy_press_drop_cancel_and_peer_guard() {
        let rules = changed_rules(Nest2dRules::default(), "linearEnabled", "true").unwrap();
        let rules = changed_rules(rules, "linearCurve", "0,0;100,0").unwrap();
        let rules = changed_rules(rules, "linearElements", "beam,0,0,0,2,0").unwrap();
        let document = Nest2dSnapshot { rules, ..Default::default() };
        let selection = vec![scene::interaction::linear_id("beam", 0)];
        let frame = Nest2dLinearResult::default();
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        let session = Session { document: &document, config: &config, transient: &transient, selection: &selection, held_reservations: &[], preview: &[], linear: Some(&frame), linear_provisional: true, nest_run: None, window_id: Some("window"), locale: Some(Locale::En) };
        let projection = session.projection();
        let marks = scene::staging::markers(document.rules.linear.as_ref().unwrap(), Some(&frame), &selection.iter().cloned().collect(), None);
        let press = pressed(&session, &projection, projection.fit.canvas(marks[0].center), false, false);
        let [Nest2dTransientMutation::SetGesture(grab), ..] = press.transient.as_slice() else { panic!("expected grab") };
        assert_eq!(grab.drag_keys, selection);
        assert!(staged_tolerance(&grab.drag_linear_distances).is_some());
        let held = Nest2dTransient { drag_keys: grab.drag_keys.clone(), drag_linear_base: grab.drag_linear_base.clone(), drag_linear_distances: grab.drag_linear_distances.clone(), drag_from: grab.drag_from.clone(), ..Default::default() };
        let session = Session { transient: &held, ..session };
        let at = projection.fit.canvas([50.0, 1.0]);
        let result = released(&session, at, false).unwrap();
        let [Nest2dMutation::SetLinearPins(change)] = result.emit.artifact_mutations.as_slice() else { panic!("expected drop") };
        assert_eq!(change.changes[0].replacement, Some(50.0));
        assert!(released(&session, at, true).unwrap().emit.artifact_mutations.is_empty());
        let mut peer = document.clone();
        peer.rules.linear.as_mut().unwrap().elements[0].end[0] = 3.0;
        assert!(released(&Session { document: &peer, ..session }, at, false).unwrap().emit.artifact_mutations.is_empty());
    }

    #[test]
    fn keyboard_selection_reaches_targets_and_waiting_copies() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/keyboard-selection.json")).unwrap();
        let scene: serde_json::Value = serde_json::from_str(include_str!("../../../🖼️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let document: Nest2dSnapshot = semio_framework_pack_json::from_json_str(&scene["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let check = |document: &Nest2dSnapshot, expected: &serde_json::Value| {
            let ids: Vec<_> = expected.as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_string()).collect();
            assert_eq!(selection_step(document, &[], true).as_deref(), Some(ids[0].as_str()));
            for index in 0..ids.len() {
                assert_eq!(selection_step(document, &[ids[index].clone()], true).as_deref(), Some(ids[(index + 1) % ids.len()].as_str()));
                assert_eq!(selection_step(document, &[ids[index].clone()], false).as_deref(), Some(ids[(index + ids.len() - 1) % ids.len()].as_str()));
            }
        };
        check(&document, &fixture["planar"]);
        let mut contoured = document.clone();
        let point = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
        contoured.stock[0].outline = Nest2dStockOutline::Contour(Nest2dContour {
            start: point(&fixture["contour"]["start"]),
            segments: fixture["contour"]["points"].as_array().unwrap().iter().map(|value| Nest2dSegment::Line(Nest2dLineSegment { to: point(value) })).collect(),
        });
        check(&contoured, &fixture["contourPlanar"]);
        for anchor in fixture["partAnchors"].as_array().unwrap() {
            let selected = vec![anchor["selected"].as_str().unwrap().to_string()];
            assert_eq!(selection_step(&document, &selected, true).as_deref(), anchor["forward"].as_str());
            assert_eq!(selection_step(&document, &selected, false).as_deref(), anchor["backward"].as_str());
        }
        let rules = changed_rules(Nest2dRules::default(), "linearEnabled", "true").unwrap();
        let rules = changed_rules(rules, "linearElements", "beam,0,0,0,2,0;beam,1,0,0,2,0").unwrap();
        check(&Nest2dSnapshot { rules, ..document }, &fixture["linear"]);
    }

    #[test]
    fn keyboard_vertex_edits_guarded_curve_and_refuses_invalid_input() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linear-keyboard-vertex.json")).unwrap();
        let rules = changed_rules(Nest2dRules::default(), "linearEnabled", "true").unwrap();
        let rules = changed_rules(rules, "linearCurve", fixture["curve"].as_str().unwrap()).unwrap();
        let document = Nest2dSnapshot { rules: rules.clone(), ..Default::default() };
        let changed = changed_rules(rules.clone(), "linearVertex", fixture["edit"].as_str().unwrap()).unwrap();
        assert_eq!(serde_json::json!(changed.linear.as_ref().unwrap().curve), fixture["expected"]);
        assert!(matches!(operations::change_linear(&document, changed.linear).as_slice(), [Nest2dMutation::ChangeLinear(_)]));
        for invalid in fixture["invalid"].as_array().unwrap() { assert!(changed_rules(rules.clone(), "linearVertex", invalid.as_str().unwrap()).is_err()); }
    }

    #[test]
    fn waiting_linear_copy_accepts_guarded_distance_and_can_unpin() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linear-waiting-distance.json")).unwrap();
        let rules = changed_rules(Nest2dRules::default(), "linearEnabled", "true").unwrap();
        let rules = changed_rules(rules, "linearCurve", fixture["curve"].as_str().unwrap()).unwrap();
        let mut rules = changed_rules(rules, "linearElements", fixture["elements"].as_str().unwrap()).unwrap();
        rules.linear.as_mut().unwrap().elements[0].pinned_distance = fixture["existingPin"].as_f64();
        let document = Nest2dSnapshot { rules, ..Default::default() };
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        let selection = vec![scene::interaction::linear_id("beam", 1)];
        let session = Session { document: &document, config: &config, transient: &transient, selection: &selection, held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: Some("window"), locale: Some(Locale::En) };
        let action = |value: &str| {
            let target = scene::interaction::linear_id("beam", fixture["authoredCopy"].as_u64().unwrap() as u32);
            let mut args = Some(DslValue::Object(vec![
                ("field".into(), DslValue::String(format!("linearDistance:{target}"))),
                ("value".into(), DslValue::String(value.into())),
                ("expectedValue".into(), DslValue::String(String::new())),
            ]));
            Nest2dEditor::command_from_action("change-rules", &mut args, &mut None).unwrap()
        };
        let selected_after_edit = vec![scene::interaction::linear_id("beam", fixture["laterSelection"].as_u64().unwrap() as u32)];
        let live_session = Session { selection: &selected_after_edit, nest_run: Some(tools::nest::RunKind::Nest), ..session };
        let result = dispatch(&action(&fixture["distance"].to_string()), &live_session).unwrap();
        let [Nest2dMutation::ChangeLinear(change)] = result.emit.artifact_mutations.as_slice() else { panic!("expected guarded plan") };
        assert_eq!(change.expected, *document.rules.linear.as_ref().unwrap());
        assert_eq!(change.replacement.elements[0].pinned_distance, fixture["existingPin"].as_f64());
        assert_eq!(change.replacement.elements[1].pinned_distance, fixture["distance"].as_f64());
        for value in fixture["invalid"].as_array().unwrap() { assert!(dispatch(&action(value.as_str().unwrap()), &session).is_err()); }
        let mut pinned = document.clone();
        pinned.rules.linear = Some(change.replacement.clone());
        let pinned_session = Session { document: &pinned, ..session };
        assert!(dispatch(&action(&fixture["distance"].to_string()), &pinned_session).is_err());
        let unpinned = dispatch(&Nest2dEditorCommand::Unpin { keys: Vec::new() }, &pinned_session).unwrap();
        let [Nest2dMutation::SetLinearPins(unpin)] = unpinned.emit.artifact_mutations.as_slice() else { panic!("expected unpin") };
        assert_eq!((unpin.changes[0].expected.copy, unpin.changes[0].replacement), (1, None));
    }

    #[test]
    fn retained_curve_draft_checks_the_original_points_during_a_run() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linear-curve-draft.json")).unwrap();
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        for case in cases.as_array().unwrap() {
            let rules = changed_rules(Nest2dRules::default(), "linearEnabled", "true").unwrap();
            let rules = changed_rules(rules, "linearGap", "7").unwrap();
            let rules = changed_rules(rules, "linearCurve", case["peer"].as_str().unwrap()).unwrap();
            let document = Nest2dSnapshot { rules, ..Default::default() };
            let mut action_args = vec![
                ("field".into(), DslValue::String("linearCurve".into())),
                ("value".into(), DslValue::String(case["draft"].as_str().unwrap().into())),
            ];
            if let Some(expected) = case["expected"].as_str() {
                action_args.push(("expectedValue".into(), DslValue::String(expected.into())));
            }
            let command = Nest2dEditor::command_from_action("change-rules", &mut Some(DslValue::Object(action_args)), &mut None).unwrap();
            let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: Some(tools::nest::RunKind::Nest), window_id: Some("window"), locale: Some(Locale::En) };
            let outcome = dispatch(&command, &session);
            if let Some(expected) = case["result"].as_str() {
                let edits = outcome.unwrap().emit.artifact_mutations;
                let [edit] = edits.as_slice() else { panic!("expected one Curve edit") };
                let updated = protocol::apply_mutation(&document, edit).unwrap().0;
                let plan = updated.rules.linear.as_ref().unwrap();
                assert_eq!(operations::linear::curve_points_text(&plan.curve), expected);
                assert_eq!(plan.gap, 7.0);
            } else {
                assert!(outcome.is_err(), "{case}");
            }
        }
    }

    #[test]
    fn live_single_transform_guards_authored_and_solver_only_rows() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/live-single-transform.json")).unwrap();
        let source: serde_json::Value = serde_json::from_str(include_str!("../../../🖼️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let document: Nest2dSnapshot = semio_framework_pack_json::from_json_str(&source["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        let mut preview = document.placements.iter().find(|row| row.key().to_string() == fixture["authored"].as_str().unwrap()).unwrap().clone();
        preview.copy = 2;
        preview.pose.x = fixture["previewX"].as_f64().unwrap();
        let delta = fixture["delta"].as_f64().unwrap();
        for (row, is_preview) in [(document.placements[0].clone(), false), (preview.clone(), true)] {
            let selection = vec![operations::instance_target(&row.key())];
            let session = Session { document: &document, config: &config, transient: &transient, selection: &selection, held_reservations: &[], preview: std::slice::from_ref(&preview), linear: None, linear_provisional: false, nest_run: None, window_id: Some("window"), locale: Some(Locale::En) };
            let command = Nest2dEditorCommand::MovePlacements { keys: Vec::new(), dx: delta, dy: 0.0 };
            let result = dispatch(&command, &session).unwrap();
            let [Nest2dMutation::ChangeCopyStates(batch)] = result.emit.artifact_mutations.as_slice() else { panic!("expected guarded placement") };
        let change = test_placement_change(&batch.changes[0]);
            assert_eq!(change.expected, if is_preview { None } else { Some(row.clone()) });
            assert_eq!(change.replacement.as_ref().unwrap().pose.x, row.pose.x + delta);
            let mut peer = document.clone();
            let mut newer = row.clone(); newer.pose.x = fixture["peerX"].as_f64().unwrap();
            crate::schema::mutations::support::upsert(&mut peer, newer);
            assert!(protocol::apply_mutation(&peer, &result.emit.artifact_mutations[0]).is_err());
        }
    }

    #[test]
    fn live_placement_skips_preview_copy_for_keyboard_and_drag() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/live-waiting-placement.json")).unwrap();
        let source: serde_json::Value = serde_json::from_str(include_str!("../../../🖼️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let mut document: Nest2dSnapshot = semio_framework_pack_json::from_json_str(&source["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let id = fixture["part"].as_str().unwrap();
        document.parts.iter_mut().find(|row| row.id == id).unwrap().quantity = fixture["partQuantity"].as_u64().unwrap() as u32;
        let mut preview = document.placements.iter().find(|row| row.part_id == id).unwrap().clone();
        preview.copy = fixture["previewCopy"].as_u64().unwrap() as u32;
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: std::slice::from_ref(&preview), linear: None, linear_provisional: false, nest_run: None, window_id: Some("window"), locale: Some(Locale::En) };
        let action = |copy: Option<String>| Nest2dEditorCommand::PlacePart { id: id.into(), stock: fixture["stock"].as_str().unwrap().into(), sheet: "1".into(), copy, x: Some("5".into()), y: Some("5".into()) };
        assert!(dispatch(&action(Some((preview.copy + 1).to_string())), &session).is_err());
        let result = dispatch(&action(None), &session).unwrap();
        let [Nest2dMutation::ChangeCopyStates(batch)] = result.emit.artifact_mutations.as_slice() else { panic!("expected guarded placement") };
        let change = test_placement_change(&batch.changes[0]);
        assert_eq!(change.expected, None);
        assert_eq!(u64::from(change.replacement.as_ref().unwrap().copy), fixture["waitingCopy"].as_u64().unwrap());
        let point = [fixture["point"][0].as_f64().unwrap(), fixture["point"][1].as_f64().unwrap()];
        let [x, y] = session.projection().fit.canvas(point);
        let drop = |copy: u32| Nest2dEditorCommand::CanvasDrop { x, y, width: 0.0, height: 0.0, data: format!("{{\"partId\":\"{id}\",\"copy\":\"{copy}\"}}") };
        assert!(dispatch(&drop(preview.copy + 1), &session).is_err());
        let result = dispatch(&drop(fixture["waitingCopy"].as_u64().unwrap() as u32 + 1), &session).unwrap();
        let [Nest2dMutation::ChangeCopyStates(batch)] = result.emit.artifact_mutations.as_slice() else { panic!("expected guarded drop") };
        let change = test_placement_change(&batch.changes[0]);
        assert_eq!(change.expected, None);
        assert_eq!(u64::from(change.replacement.as_ref().unwrap().copy), fixture["waitingCopy"].as_u64().unwrap());
    }

    #[test]
    fn live_group_layout_uses_preview_and_guards_authored_head() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/live-group-layout.json")).unwrap();
        let scene: serde_json::Value = serde_json::from_str(include_str!("../../../🖼️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let document: Nest2dSnapshot = semio_framework_pack_json::from_json_str(&scene["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut preview = document.placements.iter().find(|row| row.part_id == "a" && row.copy == 0).unwrap().clone();
        preview.copy = fixture["previewCopy"].as_u64().unwrap() as u32;
        preview.pose.x = fixture["previewX"].as_f64().unwrap();
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        let selection = vec![scene::interaction::copy_id("a", 0), scene::interaction::copy_id("a", preview.copy)];
        let session = Session { document: &document, config: &config, transient: &transient, selection: &selection, held_reservations: &[], preview: std::slice::from_ref(&preview), linear: None, linear_provisional: false, nest_run: None, window_id: Some("window"), locale: Some(Locale::En) };
        let result = dispatch(&Nest2dEditorCommand::Align { edge: "left".into() }, &session).unwrap();
        let [Nest2dMutation::ChangeCopyStates(batch)] = result.emit.artifact_mutations.as_slice() else { panic!("expected guarded preview alignment") };
        let change = test_placement_change(&batch.changes[0]);
        assert_eq!(change.expected, None);
        assert_eq!(change.replacement.as_ref().unwrap().pose.x, fixture["alignedX"].as_f64().unwrap());
        let mut raced = document.clone();
        let mut peer = preview.clone();
        peer.pose.x = fixture["peerX"].as_f64().unwrap();
        crate::schema::mutations::support::upsert(&mut raced, peer);
        assert!(protocol::apply_mutation(&raced, &result.emit.artifact_mutations[0]).is_err());
        let selection = vec![scene::interaction::copy_id("a", 0), scene::interaction::copy_id("a", 1), scene::interaction::copy_id("a", preview.copy)];
        let session = Session { selection: &selection, preview: std::slice::from_ref(&preview), ..session };
        let result = dispatch(&Nest2dEditorCommand::Distribute { horizontal: true }, &session).unwrap();
        let [Nest2dMutation::ChangeCopyStates(batch)] = result.emit.artifact_mutations.as_slice() else { panic!("expected guarded distribution") };
        let change = test_placement_change(&batch.changes[0]);
        assert_eq!(change.expected.as_ref().unwrap().copy, 1);
        assert_eq!(change.replacement.as_ref().unwrap().pose.x, fixture["distributedX"].as_f64().unwrap());
    }

    #[test]
    fn invalid_linear_drag_can_recover_but_stale_curve_cannot() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linear-drag-recovery.json")).unwrap();
        let point = |name: &str| [fixture[name][0].as_f64().unwrap(), fixture[name][1].as_f64().unwrap()];
        let rules = changed_rules(Nest2dRules::default(), "linearEnabled", "true").unwrap();
        let rules = changed_rules(rules, "linearCurve", fixture["curve"].as_str().unwrap()).unwrap();
        let document = Nest2dSnapshot { rules, ..Default::default() };
        let keys = vec![format!("linear:vertex:{}", fixture["vertex"].as_u64().unwrap())];
        let base = linear_base(&document, &keys);
        assert!(linear_drag_leaf(&document, &keys, &base, &[], point("origin"), point("first")).is_some());
        assert!(linear_drag_leaf(&document, &keys, &base, &[], point("origin"), point("invalid")).is_none());
        assert!(linear_drag_base(&document, &keys, &base).is_some());
        assert!(linear_drag_leaf(&document, &keys, &base, &[], point("origin"), point("recovered")).is_some());
        let mut peer = document.clone();
        peer.rules.linear.as_mut().unwrap().curve[1] = point("peer");
        assert!(linear_drag_base(&peer, &keys, &base).is_none());
    }

    #[test]
    fn inventory_reductions_guard_only_affected_authored_copies() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/live-quantity-guard.json")).unwrap();
        let initial = fixture["initial"].as_u64().unwrap() as u32;
        let scene: serde_json::Value = serde_json::from_str(include_str!("../../../🖼️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let mut document: Nest2dSnapshot = semio_framework_pack_json::from_json_str(&scene["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut placement = document.placements.first().expect("example placement").clone();
        document.parts.iter_mut().find(|row| row.id == placement.part_id).unwrap().quantity = initial;
        document.stock.iter_mut().find(|row| row.id == placement.stock_id).unwrap().quantity = initial;
        document.placements.clear();
        document.waiting_reservations.clear();
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: Some("window"), locale: Some(Locale::En) };
        for case in fixture["cases"].as_array().unwrap() {
            let value = fixture[case["quantity"].as_str().unwrap()].to_string();
            let command = if case["owner"] == "part" {
                Nest2dEditorCommand::ChangePart { id: placement.part_id.clone(), field: "quantity".into(), value, expected_value: None }
            } else {
                Nest2dEditorCommand::ChangeStock { id: placement.stock_id.clone(), field: "quantity".into(), value, expected_value: None }
            };
            let edits = dispatch(&command, &session).unwrap().emit.artifact_mutations;
            let [edit] = edits.as_slice() else { panic!("quantity operation") };
            let mut peer = document.clone();
            let copy = if case["peer"] == "retained" { 0 } else { initial - 1 };
            placement.copy = copy;
            placement.stock_copy = copy;
            match case["peer"].as_str().unwrap() {
                "placed" | "retained" => peer.placements.push(placement.clone()),
                "reserved" => peer.waiting_reservations.push(placement.key()),
                "none" => {}
                _ => panic!("unknown peer change"),
            }
            assert_eq!(protocol::apply_mutation(&peer, edit).is_ok(), case["accepted"].as_bool().unwrap(), "{case}");
        }
    }

    #[test]
    fn retained_inspector_draft_guards_the_edited_inventory_field_during_a_run() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/inventory-commit-witness.json")).unwrap();
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        for case in cases.as_array().unwrap() {
            let action = case["action"].as_str().unwrap();
            let field = case["field"].as_str().unwrap();
            let peer = case["peer"].as_u64();
            let required_peer = || u32::try_from(peer.unwrap()).unwrap();
            let (mut document, mut field) = (Nest2dSnapshot::default(), field.to_owned());
            let id = match action {
                "change-part" => {
                    let Nest2dMutation::CreatePart(create) = new_part("part".into(), Some("peer label".into()), 10.0, 10.0, required_peer().into()).unwrap() else { panic!("part") };
                    document.parts.push(create.part);
                    "part".to_owned()
                }
                "change-stock" => {
                    let width = if field == "width" { f64::from(required_peer()) } else { 140.0 };
                    let height = if field == "height" { f64::from(required_peer()) } else { 135.0 };
                    let quantity = if field == "quantity" { required_peer().into() } else { 5 };
                    let Nest2dMutation::CreateStock(create) = new_stock("sheet".into(), Some("peer label".into()), width, height, quantity, 0.0).unwrap() else { panic!("stock") };
                    document.stock.push(create.stock);
                    "sheet".to_owned()
                }
                "change-rules" if field == "workLimit" => {
                    document.rules.work_limit = peer;
                    String::new()
                }
                "change-rules" => {
                    document = crate::examples::curved_rails::document();
                    let id = document.rules.linear.as_ref().unwrap().elements[0].part_id.clone();
                    field = format!("{field}:{id}");
                    document.rules = changed_rules(document.rules.clone(), &field, &required_peer().to_string()).unwrap();
                    id
                }
                _ => panic!("unknown command"),
            };
            let mut args = vec![("field".into(), DslValue::String(field.clone())), ("id".into(), DslValue::String(id.clone())),
                ("value".into(), DslValue::String(case["draft"].as_str().unwrap().into()))];
            if let Some(expected) = case["expected"].as_str() {
                args.push(("expectedValue".into(), DslValue::String(expected.into())));
            }
            let command = Nest2dEditor::command_from_action(action, &mut Some(DslValue::Object(args)), &mut None).unwrap();
            for locale in [Locale::En, Locale::De] {
                let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: Some(tools::nest::RunKind::Nest), window_id: Some("window"), locale: Some(locale) };
                let result = dispatch(&command, &session);
                let Some(expected) = case["result"].as_u64() else {
                    assert!(result.is_err(), "{case}");
                    continue;
                };
                let mutations = result.unwrap().emit.artifact_mutations;
                let [mutation] = mutations.as_slice() else { panic!("one inventory edit: {case}") };
                let next = protocol::apply_mutation(&document, mutation).unwrap().0;
                let current = match action {
                    "change-part" => {
                        assert_eq!(next.parts[0].label.as_deref(), Some("peer label"));
                        u64::from(next.parts[0].quantity)
                    }
                    "change-stock" => {
                        let stock = &next.stock[0];
                        assert_eq!(stock.label.as_deref(), Some("peer label"));
                        let Nest2dStockOutline::Rectangle(size) = &stock.outline else { panic!("rectangle") };
                        match field.as_str() {
                            "width" => { assert_eq!(size.height, 135.0); size.width as u64 }
                            "height" => { assert_eq!(size.width, 140.0); size.height as u64 }
                            _ => u64::from(stock.quantity),
                        }
                    }
                    "change-rules" if field == "workLimit" => next.rules.work_limit.unwrap(),
                    "change-rules" => next.rules.linear.unwrap().elements.iter().filter(|row| row.part_id == id).count() as u64,
                    _ => unreachable!(),
                };
                assert_eq!(current, expected, "{case}");
            }
        }
    }

    #[test]
    fn retained_solver_setting_rejects_a_peer_change_before_accepting_a_noop() {
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        for (field, current, expected, draft) in [("searchLanes", "4", "2", "4"), ("curveTolerance", "0.125", "0.25", "0.125"), ("seed", "8", "7", "8")] {
            let mut document = Nest2dSnapshot::default();
            document.rules = changed_rules(document.rules.clone(), field, current).unwrap();
            let args = ["field", "expectedValue", "value"].into_iter().zip([field, expected, draft]).map(|(key, value)| (key.into(), DslValue::String(value.into()))).collect();
            let command = Nest2dEditor::command_from_action("change-rules", &mut Some(DslValue::Object(args)), &mut None).unwrap();
            for locale in [Locale::En, Locale::De] {
                let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: Some(tools::nest::RunKind::Nest), window_id: Some("window"), locale: Some(locale) };
                assert!(dispatch(&command, &session).is_err(), "{field}");
            }
        }
    }

    #[test]
    fn catalog_delete_retains_the_requested_identity_when_selection_changes() {
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        for action in ["delete-part", "delete-stock"] {
            let mut document = Nest2dSnapshot::default();
            for id in ["a", "b"] {
                let Nest2dMutation::CreatePart(part) = new_part(id.into(), None, 10.0, 10.0, 1).unwrap() else { unreachable!() };
                let Nest2dMutation::CreateStock(stock) = new_stock(id.into(), None, 100.0, 100.0, 1, 0.0).unwrap() else { unreachable!() };
                document.parts.push(part.part);
                document.stock.push(stock.stock);
            }
            let selection = [if action == "delete-part" { "part:b".to_string() } else { "stock:b".to_string() }];
            let args = || Some(DslValue::Object(vec![("id".into(), DslValue::String("a".into()))]));
            let command = Nest2dEditor::command_from_action(action, &mut args(), &mut None).unwrap();
            let dispatch_delete = |document: &Nest2dSnapshot| dispatch(&command, &Session { document, config: &config, transient: &transient, selection: &selection, held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: Some(tools::nest::RunKind::Nest), window_id: Some("window"), locale: Some(Locale::En) });
            let outcome = dispatch_delete(&document).unwrap();
            let [mutation] = outcome.emit.artifact_mutations.as_slice() else { panic!("one delete") };
            let next = protocol::apply_mutation(&document, mutation).unwrap().0;
            let ids: Vec<_> = if action == "delete-part" { next.parts.iter().map(|row| row.id.as_str()).collect() } else { next.stock.iter().map(|row| row.id.as_str()).collect() };
            assert_eq!(ids, ["b"]);
            assert!(dispatch_delete(&next).is_err());
        }
    }

    #[test]
    fn invalid_stock_resize_can_recover_but_stale_shape_cannot() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/stock-resize-recovery.json")).unwrap();
        let point = |name: &str| [fixture[name][0].as_f64().unwrap(), fixture[name][1].as_f64().unwrap()];
        let width = fixture["width"].as_f64().unwrap();
        let height = fixture["height"].as_f64().unwrap();
        let Nest2dMutation::CreateStock(create) = new_stock("sheet".into(), None, width, height, 1, 0.0).unwrap() else { panic!("expected stock") };
        let document = Nest2dSnapshot { stock: vec![create.stock], ..Default::default() };
        let keys = vec!["stock-resize:xy:sheet".to_string()];
        let base = vec![width.to_string(), height.to_string()];
        assert!(stock_resize_leaf(&document, &keys, &base, point("origin"), point("first")).is_some());
        assert!(stock_resize_leaf(&document, &keys, &base, point("origin"), point("invalid")).is_none());
        assert!(stock_resize_leaf(&document, &keys, &base, point("origin"), point("first")).is_some());
        assert!(stock_resize_leaf(&document, &keys, &base, point("origin"), point("recovered")).is_some());
        let mut peer = document.clone();
        let Nest2dStockOutline::Rectangle(size) = &mut peer.stock[0].outline else { panic!("rectangle") };
        size.width = fixture["peerWidth"].as_f64().unwrap();
        assert!(stock_resize_leaf(&peer, &keys, &base, point("origin"), point("first")).is_none());
    }


    #[test]
    fn pointer_leave_clears_hover_and_pointer_without_changing_document_or_gesture() {
        let document = Nest2dSnapshot::default();
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: None, locale: None };
        let outcome = dispatch(&Nest2dEditorCommand::CanvasPointerLeave, &session).unwrap();
        assert!(matches!(outcome.presence.as_slice(), [Nest2dPresenceMutation::SetPointer { hovered, cursor }] if hovered.is_empty() && cursor.is_empty()));
        assert!(matches!(outcome.emit.effects.as_slice(), [semio_framework::kernel::Effect::DispatchAction { action, .. }] if action == semio_plugin::INTERACTION_HOVER_ACTION_ID));
        assert!(outcome.emit.artifact_mutations.is_empty());
        assert!(outcome.transient.is_empty());
    }

    #[test]
    fn stock_quantity_refuses_to_remove_pinned_sheets() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/stock-quantity-pins.json")).unwrap();
        let Nest2dMutation::CreateStock(create) = new_stock("sheet".into(), None, 100.0, 100.0, 3, 0.0).unwrap() else { panic!("stock") };
        let Nest2dMutation::CreatePart(part) = new_part("part".into(), None, 10.0, 10.0, 1).unwrap() else { panic!("part") };
        let Nest2dMutation::CreateStock(other) = new_stock("other".into(), None, 100.0, 100.0, 3, 0.0).unwrap() else { panic!("stock") };
        let config = Nest2dConfig::default();
        let transient = Nest2dTransient::default();
        for case in fixture["cases"].as_array().unwrap() {
            let placement = Nest2dPlacement { part_id: "part".into(), copy: 0, stock_id: case["stock"].as_str().unwrap().into(), stock_copy: case["sheet"].as_u64().unwrap() as u32, pose: Nest2dPose::default(), pinned: case["pinned"].as_bool().unwrap() };
            let document = Nest2dSnapshot { parts: vec![part.part.clone()], stock: vec![create.stock.clone(), other.stock.clone()], placements: vec![placement], ..Default::default() };
            let selection = vec!["stock:sheet".into()];
            for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
                let session = Session { document: &document, config: &config, transient: &transient, selection: &selection, held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: None, locale: Some(locale) };
                let id = if case["selected"].as_bool().unwrap() { "" } else { "sheet" };
                let command = Nest2dEditorCommand::ChangeStock { id: id.into(), field: "quantity".into(), value: case["quantity"].to_string(), expected_value: Some("3".into()) };
                match dispatch(&command, &session) {
                    Err(fault) => { assert!(case["blocked"].as_bool().unwrap(), "{}", case["name"]); assert_eq!(fault.code.as_str(), fixture["code"].as_str().unwrap()); assert_eq!(fault.message, fixture[key].as_str().unwrap()); }
                    Ok(outcome) => { assert!(!case["blocked"].as_bool().unwrap(), "{}", case["name"]); assert_eq!(outcome.emit.artifact_mutations.len(), usize::from(case["quantity"].as_u64().unwrap() != 3)); }
                }
                let stale = Nest2dEditorCommand::ChangeStock { id: id.into(), field: "quantity".into(), value: case["quantity"].to_string(), expected_value: Some("4".into()) };
                let fault = match dispatch(&stale, &session) { Err(fault) => fault, Ok(_) => panic!("stale draft must be refused") };
                assert_eq!(fault.code.as_str(), "nest2d.document.invalid");
            }
        }
    }

    #[test]
    fn deleting_sheet_stock_preserves_pinned_placements_while_running() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/stock-quantity-pins.json")).unwrap();
        let Nest2dMutation::CreatePart(part) = new_part("part".into(), None, 10.0, 10.0, 1).unwrap() else { panic!("part") };
        let stocks: Vec<_> = ["sheet", "other"].into_iter().map(|id| {
            let Nest2dMutation::CreateStock(create) = new_stock(id.into(), None, 100.0, 100.0, 1, 0.0).unwrap() else { panic!("stock") };
            create.stock
        }).collect();
        let (config, transient) = (Nest2dConfig::default(), Nest2dTransient::default());
        for case in fixture["deleteCases"].as_array().unwrap() {
            let row = Nest2dPlacement { part_id: "part".into(), copy: 0, stock_id: case["stock"].as_str().unwrap().into(), stock_copy: 0, pose: Nest2dPose::default(), pinned: case["pinned"].as_bool().unwrap() };
            let document = Nest2dSnapshot { parts: vec![part.part.clone()], stock: stocks.clone(), placements: vec![row], ..Default::default() };
            let selection = vec!["stock:sheet".into()];
            for (locale, key) in [(Locale::En, "deleteEn"), (Locale::De, "deleteDe")] {
                let session = Session { document: &document, config: &config, transient: &transient, selection: &selection, held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: Some(tools::nest::RunKind::Nest), window_id: Some("window"), locale: Some(locale) };
                let id = if case["selected"].as_bool().unwrap() { "" } else { "sheet" };
                match dispatch(&Nest2dEditorCommand::DeleteStock { id: id.into() }, &session) {
                    Err(fault) => { assert!(case["blocked"].as_bool().unwrap(), "{}", case["name"]); assert_eq!(fault.code.as_str(), fixture["code"].as_str().unwrap()); assert_eq!(fault.message, fixture[key].as_str().unwrap()); }
                    Ok(outcome) => { assert!(!case["blocked"].as_bool().unwrap(), "{}", case["name"]); assert!(matches!(outcome.emit.artifact_mutations.as_slice(), [Nest2dMutation::DeleteStock(_)])); }
                }
                let resize = Nest2dEditorCommand::ChangeStock { id: "sheet".into(), field: "width".into(), value: "120".into(), expected_value: Some("100".into()) };
                let result = dispatch(&resize, &session).unwrap();
                let [Nest2dMutation::ResizeStock(change)] = result.emit.artifact_mutations.as_slice() else { panic!("guarded geometry edit") };
                assert_eq!(crate::schema::mutations::resize_stock::successor(change, &document).unwrap().placements, document.placements);
            }
        }
    }

    #[test]
    fn removing_sheet_parts_keeps_pins_and_reservations_during_run() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/stock-quantity-pins.json")).unwrap();
        let parts: Vec<_> = ["part", "other"].into_iter().map(|id| {
            let Nest2dMutation::CreatePart(create) = new_part(id.into(), None, 10.0, 10.0, 3).unwrap() else { panic!("part") };
            create.part
        }).collect();
        let Nest2dMutation::CreateStock(stock) = new_stock("sheet".into(), None, 100.0, 100.0, 1, 0.0).unwrap() else { panic!("stock") };
        let (config, transient) = (Nest2dConfig::default(), Nest2dTransient::default());
        for case in fixture["partCases"].as_array().unwrap() {
            let mut document = Nest2dSnapshot { parts: parts.clone(), stock: vec![stock.stock.clone()], ..Default::default() };
            let id = case["owner"].as_str().unwrap().to_string();
            let copy = case["copy"].as_u64().unwrap() as u32;
            match case["state"].as_str().unwrap() {
                "reserved" => document.waiting_reservations.push(Nest2dInstanceKey { part_id: id, copy }),
                state => document.placements.push(Nest2dPlacement { part_id: id, copy, stock_id: "sheet".into(), stock_copy: 0, pose: Nest2dPose::default(), pinned: state == "pinned" }),
            }
            for (locale, key) in [(Locale::En, "partEn"), (Locale::De, "partDe")] {
                let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: Some(tools::nest::RunKind::Nest), window_id: Some("window"), locale: Some(locale) };
                let command = if case["action"] == "delete" { Nest2dEditorCommand::DeletePart { id: "part".into() } } else { Nest2dEditorCommand::ChangePart { id: "part".into(), field: "quantity".into(), value: "2".into(), expected_value: Some("3".into()) } };
                match dispatch(&command, &session) {
                    Err(fault) => { assert!(case["blocked"].as_bool().unwrap(), "{case}"); assert_eq!(fault.code.as_str(), fixture["partCode"].as_str().unwrap()); assert_eq!(fault.message, fixture[key].as_str().unwrap()); }
                    Ok(outcome) => { assert!(!case["blocked"].as_bool().unwrap(), "{case}"); assert_eq!(outcome.emit.artifact_mutations.len(), 1); }
                }
                let selection = vec!["copy:part#0".into()];
                let selected = Session { selection: &selection, ..session };
                let selected_command = if case["action"] == "delete" { Nest2dEditorCommand::DeletePart { id: String::new() } } else { Nest2dEditorCommand::ChangePart { id: String::new(), field: "quantity".into(), value: "2".into(), expected_value: None } };
                assert_eq!(dispatch(&selected_command, &selected).is_err(), case["blocked"].as_bool().unwrap());
                let stale = Nest2dEditorCommand::ChangePart { id: "part".into(), field: "quantity".into(), value: "2".into(), expected_value: Some("4".into()) };
                let fault = match dispatch(&stale, &session) { Err(fault) => fault, Ok(_) => panic!("stale draft") };
                assert_eq!(fault.code.as_str(), "nest2d.document.invalid");
            }
        }
    }

    #[test]
    fn held_reserved_preview_is_selectable_without_adopting_its_pose() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/held-reservation-hit.json")).unwrap();
        let part_id = fixture["part"].as_str().unwrap();
        let stock_id = fixture["stock"].as_str().unwrap();
        let copy = fixture["copy"].as_u64().unwrap() as u32;
        let Nest2dMutation::CreatePart(part) = new_part(part_id.into(), None, 20.0, 20.0, 3).unwrap() else { panic!("part") };
        let Nest2dMutation::CreateStock(stock) = new_stock(stock_id.into(), None, 100.0, 100.0, 2, 0.0).unwrap() else { panic!("stock") };
        let key = Nest2dInstanceKey { part_id: part_id.into(), copy };
        let document = Nest2dSnapshot { parts: vec![part.part], stock: vec![stock.stock], waiting_reservations: vec![key.clone()], ..Default::default() };
        let preview = [Nest2dPlacement { part_id: part_id.into(), copy, stock_id: stock_id.into(), stock_copy: fixture["sheetCopy"].as_u64().unwrap() as u32, pose: Nest2dPose { x: fixture["position"][0].as_f64().unwrap(), y: fixture["position"][1].as_f64().unwrap(), ..Default::default() }, pinned: false }];
        let held = [key.clone()];
        let (config, transient) = (Nest2dConfig::default(), Nest2dTransient::default());
        let session = Session { document: &document, config: &config, transient: &transient, selection: &[], preview: &preview, held_reservations: &held, linear: None, linear_provisional: false, nest_run: Some(tools::nest::RunKind::Nest), window_id: Some("window"), locale: Some(Locale::En) };
        assert!(session.displayed_rows().is_empty(), "the temporary pose is never an editable row");
        assert_eq!(session.pick_rows().as_ref()[0].key(), key);
        let projection = session.projection();
        let sheet = projection.sheets.iter().find(|sheet| sheet.copy == preview[0].stock_copy).expect("held target is projected");
        let local = [fixture["point"][0].as_f64().unwrap(), fixture["point"][1].as_f64().unwrap()];
        let screen = projection.fit.canvas([sheet.offset[0] + local[0], sheet.offset[1] + local[1]]);
        let hovered = moved(&session, screen);
        let id = fixture["expectedId"].as_str().unwrap();
        assert!(hovered.presence.iter().any(|entry| matches!(entry, Nest2dPresenceMutation::SetPointer { hovered, .. } if hovered == id)));
        let picked = pressed(&session, &projection, screen, false, false);
        assert!(picked.emit.artifact_mutations.is_empty());
        assert!(picked.presence.is_empty(), "selecting a held copy starts no competing drag");
        assert!(format!("{:?}", picked.emit.effects).contains(id));
        let stale = Session { held_reservations: &[], ..session };
        assert!(stale.pick_rows().is_empty(), "a preview without the held authority stays hidden");
        let rows = session.pick_rows();
        let topology = panels::artifact::interaction_topology_with_placements(&document, &rows);
        assert_eq!(topology.domains[DOMAIN].ordered.iter().filter(|node| node.id == id).count(), 1);
        let displayed = scene::with_preview_reserved(&document, &preview, &Default::default(), &held.iter().cloned().collect());
        assert!(displayed.placements.iter().any(|row| row.key() == key && row.pinned));
    }
