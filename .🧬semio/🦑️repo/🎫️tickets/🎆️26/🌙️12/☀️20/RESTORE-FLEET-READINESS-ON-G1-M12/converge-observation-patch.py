"""🧩 Generate exact-base matching classifier and shared-fixture review patch."""

import difflib
import hashlib
import json
from pathlib import Path

ticket = Path(__file__).parent
root = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧩️converge')
changes = {}

def change(relative, old, new, count=1):
    path = root / relative
    if path not in changes:
        raw = path.read_bytes(); changes[path] = [raw, raw.decode()]
    text = changes[path][1]
    if text.count(old) != count: raise ValueError(f'{path}: expected {count} sites, got {text.count(old)}')
    changes[path][1] = text.replace(old, new)

schema = '🧬️schema/🔣️.json'
change(schema, '  "Policy": {', '  "Observation": {"enum": ["held", "incomplete", "ready"]},\n  "Policy": {')
change(schema, '    "statuses": [\n     "converged",', '    "statuses": [\n     "held",\n     "incomplete",\n     "converged",')
change(schema, '     "enum": [\n      "converged",', '     "enum": [\n      "held",\n      "incomplete",\n      "converged",', 2)
change(schema, '"en": "this machine agrees with the fleet again."', '"en": "the latest eligible observation has no known remedy differences; this does not prove a shared data cut."')
change(schema, '"de": "Diese Maschine stimmt wieder mit der Flotte überein."', '"de": "Die letzte geeignete Beobachtung zeigt keine bekannten Abhilfe-Abweichungen; dies beweist keinen gemeinsamen Datenstand."')
rust = '🦀️.rs'
needle = 'pub fn status(rows: &[PlanRow], healed: bool) -> &\'static str { if rows.is_empty() { "converged" } else if rows.iter().any(|row| !row.auto) { "blocked" } else if healed { "healing" } else { "waiting" } }'
change(rust, needle, needle + '''

/// 🔭️ Whether local and fleet evidence can support a convergence classification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Observation { Held, Incomplete, Ready }

/// 🚦️ Holds and unknown evidence precede the ordinary remedy-plan status.
pub fn observed_status(rows: &[PlanRow], healed: bool, observation: Observation, unknown_fields: bool) -> &'static str {
    match observation { Observation::Held => "held", Observation::Incomplete => "incomplete", Observation::Ready if unknown_fields => "incomplete", Observation::Ready => status(rows, healed) }
}''')
ts = '🟦️.ts'
needle = '''export function convergeStatusV1(rows:readonly ConvergePlanRowV1[],healed:boolean):ConvergeStatusNameV1{
 return rows.length===0?"converged":rows.some(row=>!row.auto)?"blocked":healed?"healing":"waiting";
}'''
change(ts, needle, needle + '''

/** 🔭️ Whether the fleet and local evidence can support a convergence classification. */
export type ConvergeObservationV1="held"|"incomplete"|"ready";

/** 🚦️ Holds and unknown evidence precede the ordinary remedy-plan status. */
export function convergeObservedStatusV1(rows:readonly ConvergePlanRowV1[],healed:boolean,observation:ConvergeObservationV1,unknownFields:boolean):ConvergeStatusNameV1{
 return observation==="held"?"held":observation!=="ready"||unknownFields!==false?"incomplete":convergeStatusV1(rows,healed);
}''')
rust_test = '🧪️tests/🦀️.rs'
path = root / rust_test
raw = path.read_bytes(); changes[path] = [raw, raw.decode() + '''
#[test]
fn held_observation_cases_match_the_shared_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/held-observation.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let observation = match row["observation"].as_str().unwrap() { "held" => Observation::Held, "ready" => Observation::Ready, _ => Observation::Incomplete };
        let plan = match row["plan"].as_str().unwrap() { "empty" => Vec::new(), "auto" => vec![PlanRow { remedy: "rescan".into(), auto: true, fields: vec!["manifest".into()] }], _ => vec![PlanRow { remedy: "guards-differ".into(), auto: false, fields: vec!["guards.pins".into()] }] };
        assert_eq!(observed_status(&plan, row["healed"] == true, observation, row["unknownFields"] == true), row["expected"].as_str().unwrap(), "{}", row["name"]);
    }
}
''']
ts_test = '🧪️tests/🟦️.ts'
change(ts_test, 'convergeStatusV1,convergeTextV1', 'convergeStatusV1,convergeObservedStatusV1,convergeTextV1')
path = root / ts_test
changes[path][1] += '''
test("held observations match the shared fixture",()=>{
 const fixture=JSON.parse(readFileSync(new URL("./🧫️fixtures/held-observation.json",import.meta.url),"utf8"));
 for(const row of fixture.cases){const rows=row.plan==="empty"?[]:[{remedy:row.plan==="auto"?"rescan":"guards-differ",auto:row.plan==="auto",fields:["manifest"]}] as const;expect(convergeObservedStatusV1(rows,row.healed,row.observation,row.unknownFields)).toBe(row.expected);}
});
'''

fixture = root / '🧪️tests/🧫️fixtures/held-observation.json'
if fixture.exists(): raise ValueError('fixture already exists')
extra = (ticket / 'converge-observation.cases.json').read_text()
parts, digests = [], {}
for path, (before, after) in changes.items():
    if path.read_bytes() != before: raise ValueError(f'source changed: {path}')
    digests[str(path)] = hashlib.sha256(before).hexdigest()
    parts.extend(difflib.unified_diff(before.decode().splitlines(keepends=True), after.splitlines(keepends=True), fromfile='a/'+str(path), tofile='b/'+str(path)))
parts.extend(difflib.unified_diff([], extra.splitlines(keepends=True), fromfile='/dev/null', tofile='b/'+str(fixture)))
out = ticket / '🗑️generated'
(out / 'converge-observation.patch').write_text(''.join(parts))
(out / 'converge-observation-base.json').write_text(json.dumps(digests, ensure_ascii=False, indent=2)+'\n')
print('convergence classifier review patch generated')
