import { readFileSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
const { createTwoFilesPatch } = createRequire(import.meta.url)("diff");
const [native, navigation, nativeTest, output] = process.argv.slice(2);
const sha = value => createHash("sha256").update(value).digest("hex");
function change(file, expected, replacements) {
  const before = readFileSync(file, "utf8");
  if (sha(before) !== expected) throw Error("Source preimage changed: " + file);
  let after = before;
  for (const [a, b] of replacements) {
    if (after.split(a).length !== 2) throw Error("Expected unique anchor: " + file);
    after = after.replace(a, b);
  }
  return createTwoFilesPatch("a/" + file, "b/" + file, before, after, "", "", { context: 3 });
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
const nativeDiff = change(native, "b70954c2e49a9dcf3fb9102657a07260316ac67202952910d4a67e83aad4f749", [
  ["fn painted(plan: &PlanLinework,", selection + "fn painted(plan: &PlanLinework,"],
  ['.map(|region| region_record(&id(&region.id), region, marked(&region.element), medium))', '.map(|region| selection_record(region_record(&id(&region.id), region, marked(&region.element), medium), &region.element, prefix == "selected:"))'],
  ['.chain(lines.into_iter().map(|line| polyline_record(&id(&line.id), line, marked(&line.element), medium)))', '.chain(lines.into_iter().map(|line| selection_record(polyline_record(&id(&line.id), line, marked(&line.element), medium), &line.element, prefix == "selected:")))'],
  ['.chain(plan.texts.iter().filter(|text| included(&text.element)).map(|text| text_record(&id(&text.id), text, marked(&text.element), medium)))', '.chain(plan.texts.iter().filter(|text| included(&text.element)).map(|text| selection_record(text_record(&id(&text.id), text, marked(&text.element), medium), &text.element, prefix == "selected:")))'],
]);
const navigationDiff = change(navigation, "0de1724101574d53b71a1535ffe657a2565a94d07c9911f8b91fc1ff175f50ed", [
  ["    else if (layer.selected && layer.id) ids.add(layer.id);", "    else if (layer.selected && (layer.pickId ?? layer.id)) ids.add((layer.pickId ?? layer.id)!);"],
  ["    if (layer.role === \"meta\" || layer.viewportAnchored || (ids && !(layer.id && ids.has(layer.id)))) continue;", "    const target = layer.pickId ?? layer.id;\n    if (layer.role === \"meta\" || layer.viewportAnchored || (ids && !(target && ids.has(target)))) continue;"],
]);
const testDiff = change(nativeTest, "0e468fdfc71831152b17d3a938177bba2de55b468204adaa5ad287b1882a8c6f", [["#[test]\nfn the_framing_revision_depends_on_the_storey()", `#[test]
fn selected_overlay_records_name_the_element_for_navigation() {
    let plan = demo_plan("st-ground");
    let element = plan.regions.iter().find(|region| region.kind == PlanKind::WallCut).map(|region| region.element.clone()).expect("cut wall");
    let selected = semio_s_artifact_bim_model_plan_linework::render::plan::highlight(&plan, &[element.clone()], Medium::Screen);
    assert!(!selected.is_empty());
    assert!(selected.iter().all(|row| row.get("selected") == Some(&DslValue::Bool(true)) && row.get("pickId").and_then(DslValue::as_str) == Some(element.as_str())));
    assert!(layers(&plan, &[], Medium::Screen).iter().all(|row| row.get("selected").is_none() && row.get("pickId").is_none()));
}

#[test]
fn the_framing_revision_depends_on_the_storey()`]]);
writeFileSync(output, nativeDiff + navigationDiff + testDiff);
