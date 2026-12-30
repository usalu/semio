import { readFileSync, writeFileSync, existsSync } from "node:fs";
import { createHash } from "node:crypto";
import { join } from "node:path";
const [ticket, frozen, nativePath, navigationPath, testPath] = process.argv.slice(2);
const generated = join(ticket, process.argv[7]);
const objectDir = join(generated, "sheet-objects");
const sha = value => createHash("sha256").update(value).digest("hex");
const draft = JSON.parse(readFileSync(join(generated, "sheet-draft-0752.json"), "utf8"));
for (const path of [nativePath, navigationPath, testPath]) if (draft.changes.some(row => row.path === path)) throw Error("Draft overlaps: " + path);
function read(path, expected) {
  const value = readFileSync(path, "utf8");
  if (sha(value) !== expected) throw Error("Wrong preimage: " + path);
  return value;
}
function replace(source, before, after) {
  if (source.split(before).length !== 2) throw Error("Non-unique anchor: " + before);
  return source.replace(before, after);
}
const rows = [];
function save(stage, path, before, after) {
  const hash = sha(after), file = join(objectDir, hash);
  if (!existsSync(file)) writeFileSync(file, after, { flag: "wx" });
  if (sha(readFileSync(file)) !== hash) throw Error("Escrow hash mismatch");
  rows.push({ stage, path, before: sha(before), after: hash, source: "object" });
}
const selection = `fn selection_record(record: DslValue, element: &str, selected: bool) -> DslValue {
    if !selected {
        return record;
    }
    let DslValue::Object(entries) = record else { return record };
    DslValue::Object(entries.into_iter().chain([
        ("selected".to_string(), DslValue::Bool(true)),
        ("pickId".to_string(), DslValue::String(element.to_string())),
    ]).collect())
}

`;
let before = read(join(generated, "am/01/objects/8dde3b76b0d1021a6bf87b91f6dd58ec5e7e0badfeaf083b23ebd33df2bef08c"), "8dde3b76b0d1021a6bf87b91f6dd58ec5e7e0badfeaf083b23ebd33df2bef08c");
let after = replace(before, "fn painted(plan: &PlanLinework,", selection + "fn painted(plan: &PlanLinework,");
for (const [a,b] of [
  ['.map(|region| region_record(&id(&region.id), region, pen_of(&plan.pens, &region.element), marked(&region.element), medium))', '.map(|region| selection_record(region_record(&id(&region.id), region, pen_of(&plan.pens, &region.element), marked(&region.element), medium), &region.element, prefix == "selected:"))'],
  ['.chain(hatches.into_iter().map(|((element, rank), lines)| hatch_record(&id(&format!("{element}/hatch/{rank}")), &lines, pen_of(&plan.pens, element), marked(element), medium)))', '.chain(hatches.into_iter().map(|((element, rank), lines)| selection_record(hatch_record(&id(&format!("{element}/hatch/{rank}")), &lines, pen_of(&plan.pens, element), marked(element), medium), element, prefix == "selected:")))'],
  ['.chain(lines.into_iter().map(|line| polyline_record(&id(&line.id), line, pen_of(&plan.pens, &line.element), marked(&line.element), medium)))', '.chain(lines.into_iter().map(|line| selection_record(polyline_record(&id(&line.id), line, pen_of(&plan.pens, &line.element), marked(&line.element), medium), &line.element, prefix == "selected:")))'],
  ['.chain(plan.texts.iter().filter(|text| included(&text.element)).map(|text| text_record(&id(&text.id), text, marked(&text.element), medium)))', '.chain(plan.texts.iter().filter(|text| included(&text.element)).map(|text| selection_record(text_record(&id(&text.id), text, marked(&text.element), medium), &text.element, prefix == "selected:")))'],
]) after = replace(after, a, b);
save("guest", nativePath, before, after);
before = read(join(frozen, navigationPath), "0de1724101574d53b71a1535ffe657a2565a94d07c9911f8b91fc1ff175f50ed");
after = replace(before, "    else if (layer.selected && layer.id) ids.add(layer.id);", "    else if (layer.selected && (layer.pickId ?? layer.id)) ids.add((layer.pickId ?? layer.id)!);");
after = replace(after, '    if (layer.role === "meta" || layer.viewportAnchored || (ids && !(layer.id && ids.has(layer.id)))) continue;', '    const target = layer.pickId ?? layer.id;\n    if (layer.role === "meta" || layer.viewportAnchored || (ids && !(target && ids.has(target)))) continue;');
save("host", navigationPath, before, after);
before = read(join(generated, "am/01/objects/d78d2656d45bccb28a3d7ed8be3d75791e2f3a1cc517a9d337128aa5c5e8200e"), "d78d2656d45bccb28a3d7ed8be3d75791e2f3a1cc517a9d337128aa5c5e8200e");
const test = `#[test]
fn selected_overlay_records_name_the_element_for_navigation() {
    let plan = demo_plan("st-ground");
    let element = plan.regions.iter().find(|region| region.kind == PlanKind::WallCut).map(|region| region.element.clone()).expect("cut wall");
    let selected = semio_s_artifact_bim_model_plan_linework::render::plan::highlight(&plan, &[element.clone()], Medium::Screen);
    assert!(!selected.is_empty());
    assert!(selected.iter().all(|row| row.get("selected") == Some(&DslValue::Bool(true)) && row.get("pickId").and_then(DslValue::as_str) == Some(element.as_str())));
    assert!(layers(&plan, &[], Medium::Screen).iter().all(|row| row.get("selected").is_none() && row.get("pickId").is_none()));
}

`;
after = replace(before, "#[test]\nfn the_framing_revision_depends_on_the_storey()", test + "#[test]\nfn the_framing_revision_depends_on_the_storey()");
save("guest", testPath, before, after);
const manifest = JSON.stringify(rows, null, 2) + "\n";
writeFileSync(join(ticket, "bim-plan-selection-fragment-0752.json"), manifest);
console.log(JSON.stringify({ fragment: sha(manifest), rows }));
