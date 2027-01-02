//! 🧪️ The kind roster agrees with the enum.

use super::{Nest2dMutation, KINDS};
use semio_framework_value::ToValue;

#[test]
fn kinds_spell_every_variant() {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../🔣️.json")).expect("schema parses");
    let variants: Vec<&str> = schema["oneOf"].as_array().expect("union").iter().map(|member| member["required"][0].as_str().expect("variant")).collect();
    let spelled: Vec<String> = KINDS.iter().map(|kind| kind.split('-').map(|word| format!("{}{}", word[..1].to_uppercase(), &word[1..])).collect()).collect();
    assert_eq!(spelled, variants);
    let mutation = Nest2dMutation::UnplacePlacements(crate::mutations::unplace_placements::UnplacePlacements { keys: Vec::new() });
    assert!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&mutation.to_value())).expect("parses").get("UnplacePlacements").is_some());
}

#[test]
fn linear_compare_and_swap_preserves_unrelated_rules_and_guards_inverse() {
    use crate::schema::snapshot::{Nest2dLinearSnapshot, Nest2dSnapshot};
    use crate::mutations::change_linear::{ChangeLinear, successor};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../✏️editor/🧪️tests/🧫️fixtures/linear-cas.json")).unwrap();
    let number = |key| fixture[key].as_f64().unwrap();
    let expected = Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0.0, 0.0], [20.0, 0.0]], elements: Vec::new(), gap: number("expectedGap") };
    let mut replacement = expected.clone();
    replacement.gap = number("replacementGap");
    let op = ChangeLinear { expected: expected.clone(), replacement: replacement.clone() };
    let mut base = Nest2dSnapshot::default();
    base.rules.linear = Some(expected.clone());
    base.rules.spacing = number("unrelatedSpacing");
    let after = successor(&op, &base).unwrap();
    assert_eq!(after.rules.spacing, base.rules.spacing);
    assert_eq!(after.rules.linear, Some(replacement.clone()));
    let inverse = super::inverse_nest2d_mutation(&base, &Nest2dMutation::ChangeLinear(op.clone())).unwrap();
    let Nest2dMutation::ChangeLinear(inverse) = &inverse[0] else { panic!("expected guarded inverse") };
    assert_eq!(successor(inverse, &after).unwrap(), base);
    let mut unrelated_after = after.clone();
    unrelated_after.rules.spacing += 1.0;
    let restored = successor(inverse, &unrelated_after).unwrap();
    assert_eq!(restored.rules.spacing, unrelated_after.rules.spacing);
    assert_eq!(restored.rules.linear, Some(expected));
    let mut concurrent = base.clone();
    concurrent.rules.linear.as_mut().unwrap().gap = number("concurrentGap");
    assert!(successor(&op, &concurrent).is_err());
    let mut changed_after = after;
    changed_after.rules.linear.as_mut().unwrap().gap = number("concurrentGap");
    assert!(successor(inverse, &changed_after).is_err());
    assert!(super::inverse_nest2d_mutation(&concurrent, &Nest2dMutation::ChangeLinear(op)).unwrap().is_empty());
}


#[test]
fn one_curve_vertex_merges_and_undo_preserves_later_peer_changes() {
    use crate::mutations::change_linear::{ChangeLinear, successor};
    use crate::schema::snapshot::{Nest2dLinearSnapshot, Nest2dSnapshot};
    let expected = Nest2dLinearSnapshot { curve: vec![[0.0, 0.0], [20.0, 0.0], [40.0, 0.0]], ..Default::default() };
    let mut replacement = expected.clone();
    replacement.curve[1][1] = 5.0;
    let edit = ChangeLinear { expected: expected.clone(), replacement };
    let mut peer = Nest2dSnapshot::default();
    peer.rules.linear = Some(expected);
    peer.rules.linear.as_mut().unwrap().curve[2][1] = 10.0;
    let mut next = successor(&edit, &peer).unwrap();
    assert_eq!(next.rules.linear.as_ref().unwrap().curve, [[0.0, 0.0], [20.0, 5.0], [40.0, 10.0]]);
    let undo = super::inverse_nest2d_mutation(&peer, &Nest2dMutation::ChangeLinear(edit.clone())).unwrap();
    let [Nest2dMutation::ChangeLinear(undo)] = undo.as_slice() else { panic!("guarded inverse") };
    next.rules.linear.as_mut().unwrap().curve[0][1] = 2.0;
    assert_eq!(successor(undo, &next).unwrap().rules.linear.unwrap().curve, [[0.0, 2.0], [20.0, 0.0], [40.0, 10.0]]);
    peer.rules.linear.as_mut().unwrap().curve[1][1] = 4.0;
    assert!(successor(&edit, &peer).is_err());
}

#[test]
fn resize_stock_preserves_metadata_and_guards_undo() {
    use crate::schema::mutations::resize_stock::{successor, ResizeStock};
    use crate::schema::snapshot::{Nest2dRectangle, Nest2dSnapshot, Nest2dStock, Nest2dStockOutline};
    use super::inverse_nest2d_mutation;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/resize-stock.json")).unwrap();
    let rectangle = |key: &str| Nest2dRectangle { width: fixture[key]["width"].as_f64().unwrap(), height: fixture[key]["height"].as_f64().unwrap() };
    let stock = Nest2dStock {
        id: "board".into(),
        label: Some(fixture["label"].as_str().unwrap().into()),
        quantity: fixture["quantity"].as_u64().unwrap() as u32,
        outline: Nest2dStockOutline::Rectangle(rectangle("initial")),
        ..Default::default()
    };
    let mut document = Nest2dSnapshot { stock: vec![stock.clone()], ..Default::default() };
    let resize = ResizeStock { id: stock.id.clone(), expected: rectangle("initial"), rectangle: rectangle("resize") };
    let next = successor(&resize, &document).unwrap();
    assert_eq!(next.stock[0].label, stock.label);
    assert_eq!(next.stock[0].quantity, stock.quantity);
    assert_eq!(next.stock[0].outline, Nest2dStockOutline::Rectangle(rectangle("resize")));
    let inverse = inverse_nest2d_mutation(&document, &Nest2dMutation::ResizeStock(resize.clone())).unwrap();
    let [Nest2dMutation::ResizeStock(undo)] = inverse.as_slice() else { panic!("expected guarded undo") };
    assert_eq!(successor(undo, &next).unwrap(), document);
    assert!(successor(undo, &document).is_err());
    assert!(successor(&ResizeStock { rectangle: rectangle("invalid"), ..resize.clone() }, &document).is_err());
    document.stock[0].outline = Nest2dStockOutline::Rectangle(rectangle("concurrent"));
    assert!(successor(&resize, &document).is_err());

    let width = ResizeStock { rectangle: rectangle("widthOnly"), ..resize.clone() };
    assert!(successor(&width, &document).is_err());
    document.stock[0].outline = Nest2dStockOutline::Rectangle(rectangle("heightOnly"));
    let merged = successor(&width, &document).unwrap();
    assert_eq!(merged.stock[0].outline, Nest2dStockOutline::Rectangle(rectangle("combined")));
    let inverse = inverse_nest2d_mutation(&document, &Nest2dMutation::ResizeStock(width)).unwrap();
    let [Nest2dMutation::ResizeStock(undo)] = inverse.as_slice() else { panic!("expected axis inverse") };
    assert_eq!(undo.expected, rectangle("combined"));
    assert_eq!(undo.rectangle, rectangle("heightOnly"));
    let mut later = merged;
    later.stock[0].outline = Nest2dStockOutline::Rectangle(rectangle("laterHeight"));
    assert_eq!(successor(undo, &later).unwrap().stock[0].outline, Nest2dStockOutline::Rectangle(rectangle("undoAfterLaterHeight")));
}

#[test]
fn guarded_placement_refuses_races_and_guarded_undo_preserves_later_moves() {
    use crate::mutations::change_placement::{successor, ChangePlacement};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/placement-guard.json")).unwrap();
    let scene: serde_json::Value = serde_json::from_str(include_str!("../../../../🖼️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut base: crate::schema::snapshot::Nest2dSnapshot = semio_framework_pack_json::from_json_str(&scene["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut placed = base.placements[0].clone();
    base.placements.retain(|row| row.key() != placed.key());
    placed.pose.x = fixture["newX"].as_f64().unwrap();
    let insert = ChangePlacement { expected: None, replacement: Some(placed.clone()) };
    let event = Nest2dMutation::ChangePlacement(insert.clone());
    let encoded = semio_framework_pack_json::to_json_string(&event);
    let parsed: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    assert!(parsed["ChangePlacement"].get("expected").is_none());
    assert!(parsed["ChangePlacement"].get("replacement").is_some());
    let decoded: Nest2dMutation = semio_framework_pack_json::from_json_str(&encoded, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(decoded, event);
    let text = crate::standards::v1::subsets::any::io::text::mutations::print_op(&event);
    assert_eq!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(&text).unwrap(), event);
    let bytes = crate::standards::v1::subsets::any::io::binary::mutations::encode_op(&event).unwrap();
    assert_eq!(crate::standards::v1::subsets::any::io::binary::mutations::decode_op(&bytes).unwrap(), event);
    let after = successor(&insert, &base).unwrap();
    let inverse = super::inverse_nest2d_mutation(&base, &Nest2dMutation::ChangePlacement(insert.clone())).unwrap();
    let [Nest2dMutation::ChangePlacement(undo)] = inverse.as_slice() else { panic!("expected guarded undo") };
    assert_eq!(successor(undo, &after).unwrap(), base);
    let mut raced = after.clone();
    let concurrent = raced.placements.iter_mut().find(|row| row.key() == placed.key()).unwrap();
    concurrent.pose.x = fixture["racingX"].as_f64().unwrap();
    assert!(successor(&insert, &raced).is_err());
    assert!(successor(undo, &raced).is_err());
    assert!(super::inverse_nest2d_mutation(&raced, &Nest2dMutation::ChangePlacement(insert)).unwrap().is_empty());
    let mut unrelated = after;
    unrelated.placements.iter_mut().find(|row| row.key() != placed.key()).unwrap().pose.x = fixture["otherX"].as_f64().unwrap();
    let undone = successor(undo, &unrelated).unwrap();
    assert_eq!(undone.placements, unrelated.placements.into_iter().filter(|row| row.key() != placed.key()).collect::<Vec<_>>());
}

#[test]
fn guarded_stock_quantity_prunes_and_restores_exactly() {
    use crate::mutations::set_stock_quantity::SetStockQuantity;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/stock-quantity.json")).unwrap();
    let original = include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🔢️set-stock-quantity/📐️lowers-the-quantity/📸️snapshot/⬅️before/🔣️.json");
    let mut base: crate::schema::snapshot::Nest2dSnapshot = semio_framework_pack_json::from_json_str(original, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let id = fixture["id"].as_str().unwrap();
    let stock = base.stock.iter_mut().find(|row| row.id == id).unwrap();
    stock.label = Some(fixture["concurrentLabel"].as_str().unwrap().into());
    if let crate::schema::snapshot::Nest2dStockOutline::Rectangle(size) = &mut stock.outline { size.width = fixture["newWidth"].as_f64().unwrap(); }
    let edit = SetStockQuantity { id: id.into(), expected: fixture["expected"].as_u64().unwrap() as u32, quantity: fixture["quantity"].as_u64().unwrap() as u32, restore: Vec::new(), expected_pruned: None };
    let event = Nest2dMutation::SetStockQuantity(edit.clone());
    use crate::mutations::change_stock::{ChangeStock, StockFieldEdit};
    let metadata = ChangeStock { id: id.into(), edit: StockFieldEdit::Label {
        expected: base.stock.iter().find(|row| row.id == id).unwrap().label.clone(), replacement: Some("new label".into()),
    } };
    let metadata_first = semio_os_kernel::apply_mutation(&base, &Nest2dMutation::ChangeStock(metadata.clone())).unwrap().0;
    let metadata_diff = crate::diff::Nest2dDiff::between(&base, &metadata_first);
    assert!(metadata_diff.stock.modified.iter().all(|row| row.patch.quantity.is_none()));
    let metadata_undo = super::inverse_nest2d_mutation(&base, &Nest2dMutation::ChangeStock(metadata.clone())).unwrap();
    let quantity_after_metadata = edit.successor::<Nest2dMutation>(&metadata_first).unwrap();
    let quantity_first = edit.successor::<Nest2dMutation>(&base).unwrap();
    let metadata_after_quantity = semio_os_kernel::apply_mutation(&quantity_first, &Nest2dMutation::ChangeStock(metadata)).unwrap().0;
    assert_eq!(quantity_after_metadata, metadata_after_quantity);
    let [Nest2dMutation::ChangeStock(undo_metadata)] = metadata_undo.as_slice() else { panic!("expected metadata inverse") };
    let restored_metadata = semio_os_kernel::apply_mutation(&metadata_after_quantity, &Nest2dMutation::ChangeStock(undo_metadata.clone())).unwrap().0;
    assert_eq!(restored_metadata, quantity_first);
    let increase = SetStockQuantity { id: id.into(), expected: edit.expected, quantity: edit.expected + 1, restore: Vec::new(), expected_pruned: None };
    let mut increased = increase.successor::<Nest2dMutation>(&base).unwrap();
    let undo = super::inverse_nest2d_mutation(&base, &Nest2dMutation::SetStockQuantity(increase)).unwrap();
    let [Nest2dMutation::SetStockQuantity(undo)] = undo.as_slice() else { panic!("expected guarded quantity undo") };
    let mut newer = increased.placements[0].clone();
    newer.copy = 1;
    newer.stock_copy = edit.expected;
    increased.placements.push(newer);
    assert!(undo.successor::<Nest2dMutation>(&increased).is_err());
    let next = edit.successor::<Nest2dMutation>(&base).unwrap();
    let row = next.stock.iter().find(|row| row.id == id).unwrap();
    assert_eq!(row.label.as_deref(), fixture["concurrentLabel"].as_str());
    assert_eq!(row.outline, base.stock.iter().find(|row| row.id == id).unwrap().outline);
    assert!(!next.placements.iter().any(|row| row.part_id == fixture["removedPart"].as_str().unwrap() && row.copy == fixture["removedCopy"].as_u64().unwrap() as u32));
    let inverse = super::inverse_nest2d_mutation(&base, &event).unwrap();
    let [Nest2dMutation::SetStockQuantity(undo)] = inverse.as_slice() else { panic!("expected one atomic inverse") };
    assert_eq!(undo.successor::<Nest2dMutation>(&next).unwrap(), base);
    assert!(edit.successor::<Nest2dMutation>(&next).is_err());
    let mut raced = next.clone();
    let mut collision = base.placements.iter().find(|row| row.part_id == fixture["removedPart"].as_str().unwrap() && row.copy == fixture["removedCopy"].as_u64().unwrap() as u32).unwrap().clone();
    collision.stock_copy = 0;
    raced.placements.push(collision);
    raced.placements.sort_by_key(|row| row.key());
    assert!(undo.successor::<Nest2dMutation>(&raced).is_err());
    assert_eq!(raced.stock.iter().find(|row| row.id == id).unwrap().quantity, edit.quantity);
    let redo = super::inverse_nest2d_mutation(&next, &Nest2dMutation::SetStockQuantity(undo.clone())).unwrap();
    let [Nest2dMutation::SetStockQuantity(redo)] = redo.as_slice() else { panic!("expected one guarded redo") };
    assert_eq!(redo.successor::<Nest2dMutation>(&base).unwrap(), next);
    let mut altered = base.clone();
    altered.placements.iter_mut().find(|row| row.stock_id == id && row.stock_copy >= edit.quantity).unwrap().pose.x += 1.0;
    assert!(redo.successor::<Nest2dMutation>(&altered).is_err());
    let json = semio_framework_pack_json::to_json_string(&event);
    let _: serde_json::Value = serde_json::from_str(&json).unwrap();
    let decoded: Nest2dMutation = semio_framework_pack_json::from_json_str(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(decoded, event);
    let text = crate::standards::v1::subsets::any::io::text::mutations::print_op(&event);
    assert_eq!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(&text).unwrap(), event);
    let bytes = crate::standards::v1::subsets::any::io::binary::mutations::encode_op(&event).unwrap();
    assert_eq!(crate::standards::v1::subsets::any::io::binary::mutations::decode_op(&bytes).unwrap(), event);
}

#[test]
fn guarded_part_quantity_and_atomic_undo_preserve_metadata() {
    use crate::mutations::set_part_quantity::SetPartQuantity;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/part-quantity.json")).unwrap();
    let original = include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🔢️set-part-quantity/✏️lowers-the-quantity/📸️snapshot/⬅️before/🔣️.json");
    let base: crate::schema::snapshot::Nest2dSnapshot = semio_framework_pack_json::from_json_str(original, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let id = fixture["id"].as_str().unwrap();
    let change = SetPartQuantity { restore_reservations: Vec::new(), expected_pruned_reservations: None, id: id.into(), expected: fixture["expected"].as_u64().unwrap() as u32, quantity: fixture["quantity"].as_u64().unwrap() as u32, restore: Vec::new(), expected_pruned: None };
    let event = Nest2dMutation::SetPartQuantity(change.clone());
    let mut metadata = base.parts.iter().find(|row| row.id == id).unwrap().clone();
    metadata.label = Some("new label".into());
    let metadata = crate::mutations::change_part::ChangePart::between(base.parts.iter().find(|row| row.id == id).unwrap(), &metadata, "label").unwrap();
    let metadata_first = crate::mutations::change_part::diff::successor(&metadata, &base).unwrap();
    let metadata_diff = crate::diff::Nest2dDiff::between(&base, &metadata_first);
    assert!(metadata_diff.parts.modified.iter().all(|row| row.patch.quantity.is_none()));
    let after = change.successor::<Nest2dMutation>(&base).unwrap();
    assert_eq!(change.successor::<Nest2dMutation>(&metadata_first).unwrap(), crate::mutations::change_part::diff::successor(&metadata, &after).unwrap());
    let inverse = super::inverse_nest2d_mutation(&base, &event).unwrap();
    let [Nest2dMutation::SetPartQuantity(undo)] = inverse.as_slice() else { panic!("expected one atomic inverse") };
    assert_eq!(undo.successor::<Nest2dMutation>(&after).unwrap(), base);
    let redo = super::inverse_nest2d_mutation(&after, &Nest2dMutation::SetPartQuantity(undo.clone())).unwrap();
    let [Nest2dMutation::SetPartQuantity(redo)] = redo.as_slice() else { panic!("expected guarded redo") };
    assert_eq!(redo.successor::<Nest2dMutation>(&base).unwrap(), after);
    let mut changed = base.clone();
    changed.placements.iter_mut().find(|row| row.part_id == id && row.copy >= change.quantity).unwrap().pose.x += 1.0;
    assert!(redo.successor::<Nest2dMutation>(&changed).is_err());
    let mut raced = after.clone();
    let target = &undo.restore[0];
    raced.stock.iter_mut().find(|row| row.id == target.stock_id).unwrap().quantity = target.stock_copy;
    raced.placements.retain(|row| row.stock_id != target.stock_id || row.stock_copy < target.stock_copy);
    assert!(undo.successor::<Nest2dMutation>(&raced).is_err());
    assert_eq!(raced.parts.iter().find(|row| row.id == id).unwrap().quantity, change.quantity);
    let encoded = semio_framework_pack_json::to_json_string(&event);
    let _: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    let decoded: Nest2dMutation = semio_framework_pack_json::from_json_str(&encoded, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(decoded, event);
    let text = crate::standards::v1::subsets::any::io::text::mutations::print_op(&event);
    assert_eq!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(&text).unwrap(), event);
    let bytes = crate::standards::v1::subsets::any::io::binary::mutations::encode_op(&event).unwrap();
    assert_eq!(crate::standards::v1::subsets::any::io::binary::mutations::decode_op(&bytes).unwrap(), event);
}

#[test]
fn kind_undo_restores_the_owner_and_its_rows_as_one_guarded_leaf() {
    use crate::schema::snapshot::Nest2dSnapshot;
    use protocol::{ColdMutation, MutationAdmission, OpBinary};
    let decode = |raw| semio_framework_pack_json::from_json_str::<Nest2dSnapshot>(raw, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let def: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/kind-restore.json")).unwrap();
    let cases = [
        (decode(include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-part/🗑️removes-and-unplaces/📸️snapshot/⬅️before/🔣️.json")), semio_framework_pack_json::from_json_str::<Nest2dMutation>(include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-part/🗑️removes-and-unplaces/🦠️mutation/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()),
        (decode(include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧨️delete-stock/🧨️removes-and-unplaces/📸️snapshot/⬅️before/🔣️.json")), semio_framework_pack_json::from_json_str::<Nest2dMutation>(include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧨️delete-stock/🧨️removes-and-unplaces/🦠️mutation/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()),
    ];
    let apply = |mutation: &Nest2dMutation, document: &Nest2dSnapshot| {
        let MutationAdmission::Admitted(outcome) = mutation.diff(document).admit() else { return None };
        Some(protocol::apply_diff_cold(outcome.diff(), document).unwrap())
    };
    for (index, (base, deletion)) in cases.into_iter().enumerate() {
        let fixture = &def[index];
        let deleted = apply(&deletion, &base).unwrap();
        assert_eq!(base.placements.len() - deleted.placements.len(), fixture["copyCount"].as_u64().unwrap() as usize);
        let inverse = super::inverse_nest2d_mutation(&base, &deletion).unwrap();
        let [restore] = inverse.as_slice() else { panic!("expected one atomic restore") };
        let restore = Nest2dMutation::decode_op(&restore.encode_op().unwrap()).unwrap();
        assert_eq!(apply(&restore, &deleted), Some(base.clone()));
        let redo = super::inverse_nest2d_mutation(&deleted, &restore).unwrap();
        let [redo] = redo.as_slice() else { panic!("expected one guarded deletion") };
        assert_eq!(apply(redo, &base), Some(deleted.clone()));
        let label = Some(fixture["changedLabel"].as_str().unwrap().to_owned());
        let counterpart = fixture["counterpartId"].as_str().unwrap();
        let mut changed = deleted.clone();
        if fixture["owner"] == "part" {
            changed.stock.iter_mut().find(|row| row.id == counterpart).unwrap().label = label;
        } else {
            changed.parts.iter_mut().find(|row| row.id == counterpart).unwrap().label = label;
        }
        assert!(apply(&restore, &changed).is_none());
        assert!(apply(&restore, &base).is_none());
        if let Nest2dMutation::DeleteStock(change) = &deletion {
            let mut occupied = deleted.clone();
            let mut other = base.stock.iter().find(|row| row.id == change.id).unwrap().clone();
            other.id = "peer-stock".into();
            occupied.stock.push(other);
            occupied.stock.sort_by(|left, right| left.id.cmp(&right.id));
            let mut peer = base.placements.iter().find(|row| row.stock_id == change.id).unwrap().clone();
            peer.stock_id = "peer-stock".into();
            occupied.placements.push(peer);
            occupied.placements.sort_by_key(crate::schema::snapshot::Nest2dPlacement::key);
            assert!(apply(&restore, &occupied).is_none());
        }
        let mut intervening = base.clone();
        let row = intervening.placements.iter_mut().find(|row| match &deletion {
            Nest2dMutation::DeletePart(change) => row.part_id == change.id,
            Nest2dMutation::DeleteStock(change) => row.stock_id == change.id,
            _ => false,
        }).unwrap();
        row.pose.x += 1.0;
        assert!(apply(redo, &intervening).is_none());
    }
}

#[test]
fn guarded_batch_refuses_any_conflict_and_undoes_atomically() {
    use crate::mutations::{change_placement::ChangePlacement, change_placements::ChangePlacements};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/guarded-batch.json")).unwrap();
    let scene: serde_json::Value = serde_json::from_str(include_str!("../../../../🖼️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let base: crate::schema::snapshot::Nest2dSnapshot = semio_framework_pack_json::from_json_str(&scene["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let changes = fixture["indices"].as_array().unwrap().iter().map(|value| {
        let old = base.placements[value.as_u64().unwrap() as usize].clone();
        let mut next = old.clone(); next.pose.x += fixture["shift"].as_f64().unwrap();
        ChangePlacement { expected: Some(old), replacement: Some(next) }
    }).collect();
    let batch = ChangePlacements { changes };
    let event = Nest2dMutation::ChangePlacements(batch.clone());
    let after = batch.successor::<Nest2dMutation>(&base).unwrap();
    let inverse = super::inverse_nest2d_mutation(&base, &event).unwrap();
    let [Nest2dMutation::ChangePlacements(undo)] = inverse.as_slice() else { panic!("expected one inverse") };
    assert_eq!(undo.successor::<Nest2dMutation>(&after).unwrap(), base);
    let mut raced = base.clone();
    raced.placements[1].pose.x += fixture["peerShift"].as_f64().unwrap();
    assert!(batch.successor::<Nest2dMutation>(&raced).is_err());
    assert_eq!(raced.placements[0], base.placements[0]);
    let encoded = semio_framework_pack_json::to_json_string(&event);
    let _: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    let decoded: Nest2dMutation = semio_framework_pack_json::from_json_str(&encoded, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(decoded, event);
    let text = crate::standards::v1::subsets::any::io::text::mutations::print_op(&event);
    assert_eq!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(&text).unwrap(), event);
    let bytes = crate::standards::v1::subsets::any::io::binary::mutations::encode_op(&event).unwrap();
    assert_eq!(crate::standards::v1::subsets::any::io::binary::mutations::decode_op(&bytes).unwrap(), event);
}

#[test]
fn quantity_restores_reserved_copies_atomically() {
    use crate::mutations::set_part_quantity::SetPartQuantity;
    use crate::schema::snapshot::{Nest2dSnapshot, Nest2dInstanceKey};
    let input = include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🔢️set-part-quantity/✏️lowers-the-quantity/📸️snapshot/⬅️before/🔣️.json");
    let mut base: Nest2dSnapshot = semio_framework_pack_json::from_json_str(input, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let key = Nest2dInstanceKey { part_id: "bracket".into(), copy: 1 }; base.waiting_reservations.push(key.clone());
    let change = SetPartQuantity { id: "bracket".into(), expected: 3, quantity: 1, restore: Vec::new(), expected_pruned: None, restore_reservations: Vec::new(), expected_pruned_reservations: None };
    let after = change.successor::<Nest2dMutation>(&base).unwrap(); assert!(after.waiting_reservations.is_empty());
    let inverse = super::inverse_nest2d_mutation(&base, &Nest2dMutation::SetPartQuantity(change)).unwrap();
    let [Nest2dMutation::SetPartQuantity(undo)] = inverse.as_slice() else { panic!("expected one inverse") };
    assert_eq!(undo.restore_reservations, vec![key]); assert_eq!(undo.successor::<Nest2dMutation>(&after).unwrap(), base);
}

#[test]
fn guarded_part_fields_commute_and_undo_preserves_peer_changes() {
    use crate::mutations::change_part::{ChangePart, PartFieldEdit};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/part-field-guard.json")).unwrap();
    let source = include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🔢️set-part-quantity/✏️lowers-the-quantity/📸️snapshot/⬅️before/🔣️.json");
    let mut base: crate::schema::snapshot::Nest2dSnapshot = semio_framework_pack_json::from_json_str(source, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let part = &mut base.parts[0];
    part.priority = fixture["priority"].as_i64().unwrap() as i32;
    part.spacing = Some(fixture["spacing"].as_f64().unwrap());
    part.label = Some(fixture["label"].as_str().unwrap().into());
    let id = part.id.clone();
    let priority = ChangePart { id: id.clone(), edit: PartFieldEdit::Priority { expected: part.priority, replacement: fixture["nextPriority"].as_i64().unwrap() as i32 } };
    let spacing = ChangePart { id: id.clone(), edit: PartFieldEdit::Spacing { expected: part.spacing, replacement: Some(fixture["nextSpacing"].as_f64().unwrap()) } };
    let apply = |event: &ChangePart, document: &crate::schema::snapshot::Nest2dSnapshot| crate::mutations::change_part::diff::successor(event, document).unwrap();
    let first = apply(&priority, &base);
    let merged = apply(&spacing, &first);
    assert_eq!(merged, apply(&priority, &apply(&spacing, &base)));
    assert!(crate::mutations::change_part::diff::successor(&priority, &first).is_err());
    let clear = ChangePart { id: id.clone(), edit: PartFieldEdit::Label { expected: Some(fixture["label"].as_str().unwrap().into()), replacement: None } };
    assert_eq!(apply(&clear, &merged).parts[0].label, None);
    let clear_event = Nest2dMutation::ChangePart(clear);
    let clear_bytes = crate::standards::v1::subsets::any::io::binary::mutations::encode_op(&clear_event).unwrap();
    assert_eq!(crate::standards::v1::subsets::any::io::binary::mutations::decode_op(&clear_bytes).unwrap(), clear_event);
    let event = Nest2dMutation::ChangePart(priority.clone());
    let inverse = super::inverse_nest2d_mutation(&base, &event).unwrap();
    let [Nest2dMutation::ChangePart(undo)] = inverse.as_slice() else { panic!("expected one field undo") };
    let undone = apply(undo, &merged);
    assert_eq!(undone.parts[0].priority, base.parts[0].priority);
    assert_eq!(undone.parts[0].spacing, merged.parts[0].spacing);
    let text = crate::standards::v1::subsets::any::io::text::mutations::print_op(&event);
    assert_eq!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(&text).unwrap(), event);
    let bytes = crate::standards::v1::subsets::any::io::binary::mutations::encode_op(&event).unwrap();
    assert_eq!(crate::standards::v1::subsets::any::io::binary::mutations::decode_op(&bytes).unwrap(), event);
}

#[test]
fn contour_anchor_events_are_guarded_compact_and_composable() {
    use crate::diff::ContourAnchorEdit;
    use crate::schema::mutations::move_stock_anchor::MoveStockAnchor;
    use crate::schema::snapshot::{inventory_row_source, Nest2dContour, Nest2dSnapshot, Nest2dStock, Nest2dStockOutline};
    use semio_os_kernel::{ColdMutation as _, ColdMutationDiff as _};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/contour-anchor.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let contour: Nest2dContour = semio_framework_pack_json::from_json_str(&case["before"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let anchor = case["anchor"].as_u64().unwrap() as u32;
        let original = if anchor == 0 { contour.start } else { contour.segments[anchor as usize - 1].to() };
        let moved = [original[0] + case["delta"][0].as_f64().unwrap(), original[1] + case["delta"][1].as_f64().unwrap()];
        let edit = ContourAnchorEdit::from_drag(&contour, anchor, moved).unwrap();
        let stock = Nest2dStock { id: "sheet".into(), quantity: 1, cost: 4.0, outline: Nest2dStockOutline::Contour(contour), ..Default::default() };
        let base = Nest2dSnapshot { stock: vec![stock.clone()], ..Default::default() };
        let op = MoveStockAnchor { id: stock.id.clone(), source: inventory_row_source(&stock.outline), edit };
        if case["refuse"].as_bool().unwrap_or(false) { assert!(op.changed(&stock).is_err()); continue; }
        let event = Nest2dMutation::MoveStockAnchor(op.clone());
        let mut peer = base.clone(); peer.stock[0].cost = 7.0;
        let next = semio_os_kernel::apply_mutation(&peer, &event).unwrap().0;
        let expected: Nest2dContour = semio_framework_pack_json::from_json_str(&case["after"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert_eq!(next.stock[0].outline, Nest2dStockOutline::Contour(expected));
        assert_eq!(next.stock[0].cost, 7.0);
        let (unchanged, refusal) = semio_os_kernel::apply_mutation(&next, &event).unwrap();
        assert_eq!(unchanged, next);
        assert!(!refusal.is_empty());
        let inverse = super::inverse_nest2d_mutation(&peer, &event).unwrap();
        assert_eq!(semio_os_kernel::apply_mutation(&next, &inverse[0]).unwrap().0, peer);
        let bytes = crate::standards::v1::subsets::any::io::binary::mutations::encode_op(&event).unwrap();
        assert_eq!(crate::standards::v1::subsets::any::io::binary::mutations::decode_op(&bytes).unwrap(), event);
        let text = crate::standards::v1::subsets::any::io::text::mutations::print_op(&event);
        assert_eq!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(&text).unwrap(), event);
        let first = event.diff(&peer).diff().clone();
        let [Nest2dMutation::MoveStockAnchor(undo)] = inverse.as_slice() else { panic!("expected anchor undo") };
        let second = Nest2dMutation::MoveStockAnchor(undo.clone()).diff(&next).diff().clone();
        let mut combined = first;
        combined.absorb(second);
        assert_eq!(semio_os_kernel::apply_diff_cold(&combined, &peer).unwrap(), peer);
    }
}


#[test]
fn guarded_stock_fields_apply_and_compose_without_overwriting_other_edits() {
    use crate::schema::snapshot::Nest2dSnapshot;
    use semio_os_kernel::{ColdMutation as _, ColdMutationDiff as _};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/stock-field-concurrency.json")).unwrap();
    let source = include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧨️delete-stock/🧨️removes-and-unplaces/📸️snapshot/⬅️before/🔣️.json");
    let base: Nest2dSnapshot = semio_framework_pack_json::from_json_str(source, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let event = |name| -> Nest2dMutation {
        let mut edit = fixture[name].clone();
        edit["kind"] = serde_json::json!(name);
        let wire = serde_json::json!({ "ChangeStock": { "id": fixture["stockId"], "edit": edit } });
        semio_framework_pack_json::from_json_str(&wire.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
    };
    let apply = |document: &Nest2dSnapshot, event: &Nest2dMutation| {
        let (next, messages) = semio_os_kernel::apply_mutation(document, event).unwrap();
        assert!(messages.is_empty(), "{messages:?}");
        next
    };
    let cost = event("cost");
    let outline = event("outline");
    let left = event("marginLeft");
    let right = event("marginRight");
    let label = event("label");

    let new_outline = apply(&base, &outline);
    let with_cost = apply(&new_outline, &cost);
    assert_eq!(with_cost, apply(&apply(&base, &cost), &outline));
    let inverse = super::inverse_nest2d_mutation(&base, &cost).unwrap();
    assert_eq!(apply(&with_cost, &inverse[0]), new_outline);
    let (unchanged, refusal) = semio_os_kernel::apply_mutation(&with_cost, &cost).unwrap();
    assert_eq!(unchanged, with_cost);
    assert!(!refusal.is_empty());

    let new_left = apply(&base, &left);
    let both = apply(&new_left, &right);
    assert_eq!(both, apply(&apply(&base, &right), &left));
    let mut composed = left.diff(&base).diff().clone();
    composed.absorb(right.diff(&new_left).diff().clone());
    assert_eq!(semio_os_kernel::apply_diff_cold(&composed, &base).unwrap(), both);
    let [row] = composed.stock.modified.as_slice() else { panic!("expected one margin patch"); };
    let margin = row.patch.margin.as_ref().unwrap();
    assert!(margin.left.is_some() && margin.right.is_some());
    assert!(margin.top.is_none() && margin.bottom.is_none());

    let updated = apply(&both, &label);
    let undo_label = super::inverse_nest2d_mutation(&base, &label).unwrap();
    assert_eq!(apply(&updated, &undo_label[0]), both);
    let bytes = crate::standards::v1::subsets::any::io::binary::mutations::encode_op(&label).unwrap();
    assert_eq!(crate::standards::v1::subsets::any::io::binary::mutations::decode_op(&bytes).unwrap(), label);
}


#[test]
fn guarded_rules_compose_with_linear_and_preserve_peer_edits() {
    use crate::mutations::change_rules::{ChangeRules, RuleFieldEdit};
    use crate::mutations::change_linear::ChangeLinear;
    use crate::schema::snapshot::{Nest2dLinearSnapshot, Nest2dSnapshot};
    use semio_os_kernel::{ColdMutation as _, ColdMutationDiff as _};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/rules-field-guard.json")).unwrap();
    let number = |name| fixture[name].as_u64().unwrap();
    let mut base = Nest2dSnapshot::default();
    base.rules.seed = number("seed");
    base.rules.work_limit = Some(number("workLimit"));
    base.rules.linear = Some(Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0.0, 0.0], [100.0, 0.0]], elements: Vec::new(), gap: fixture["pin"].as_f64().unwrap() });
    let seed = Nest2dMutation::ChangeRules(ChangeRules { edit: RuleFieldEdit::Seed { expected: base.rules.seed, replacement: number("nextSeed") } });
    let mut replacement = base.rules.linear.clone().unwrap();
    replacement.gap = fixture["nextPin"].as_f64().unwrap();
    let target = Nest2dMutation::ChangeLinear(ChangeLinear { expected: base.rules.linear.clone().unwrap(), replacement });
    let apply = |document: &Nest2dSnapshot, event: &Nest2dMutation| {
        let (after, messages) = semio_os_kernel::apply_mutation(document, event).unwrap();
        assert!(messages.is_empty());
        after
    };
    let seeded = apply(&base, &seed);
    let targeted = apply(&base, &target);
    let merged = apply(&seeded, &target);
    assert_eq!(merged, apply(&targeted, &seed));
    assert!(!semio_os_kernel::apply_mutation(&seeded, &seed).unwrap().1.is_empty());
    let inverse = super::inverse_nest2d_mutation(&base, &seed).unwrap();
    assert_eq!(apply(&merged, &inverse[0]), targeted);
    let mut forward = seed.diff(&base).diff().clone();
    forward.absorb(target.diff(&seeded).diff().clone());
    let mut reverse = target.diff(&base).diff().clone();
    reverse.absorb(seed.diff(&targeted).diff().clone());
    assert_eq!(semio_os_kernel::apply_diff_cold(&forward, &base).unwrap(), merged);
    assert_eq!(semio_os_kernel::apply_diff_cold(&reverse, &base).unwrap(), merged);
    let disable = Nest2dMutation::ChangeRules(ChangeRules { edit: RuleFieldEdit::Linear { expected: base.rules.linear.clone(), replacement: None } });
    assert!(!semio_os_kernel::apply_mutation(&targeted, &disable).unwrap().1.is_empty());
    let clear = Nest2dMutation::ChangeRules(ChangeRules { edit: RuleFieldEdit::WorkLimit { expected: base.rules.work_limit, replacement: None } });
    assert_eq!(apply(&merged, &clear).rules.work_limit, None);
    let bytes = crate::standards::v1::subsets::any::io::binary::mutations::encode_op(&seed).unwrap();
    assert_eq!(crate::standards::v1::subsets::any::io::binary::mutations::decode_op(&bytes).unwrap(), seed);
    let text = crate::standards::v1::subsets::any::io::text::mutations::print_op(&seed);
    assert_eq!(crate::standards::v1::subsets::any::io::text::mutations::parse_op(&text).unwrap(), seed);
}
