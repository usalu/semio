from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

root = next(Path("✏️s").glob("*plugins/*nest/*artifacts/*2d/*standards/*1/*subsets/*any"))
engine = next(Path("✏️s").glob("*plugins/*nest/*engine"))
snapshot = next(root.glob("*schema/*snapshot/*.rs")).read_text()
mutations = (root / "🧬️schema/🧬️mutations/📏️linear-result/🦀️.rs").read_text()
scene = (root / "🖼️scene/🦀️.rs").read_text()
validation = next(root.glob("*schema/*snapshot/*validation/*.rs")).read_text()
linear_admission = validation.split("pub fn validate_snapshot", 1)[1]
linear_admission = linear_admission[linear_admission.index("    if let Some(result) = &snapshot.linear_result"):linear_admission.index("    snapshot.placements.iter().try_for_each")]
linear_admission = linear_admission.replace("    validate_waiting_reservations(snapshot, &snapshot.waiting_reservations)?;\n", "")

fixture = json.loads(next(root.glob("*tests/*fixtures/linear-result-wire.json")).read_text())
plan = fixture["base"]["rules"]["linear"]
stored = fixture["stored"]
result = stored["result"]
undo_fixture = next(root.glob("*tests/*fixtures/*mutations/*unseal-linear-result/*/*mutation/*.json"))
truncate_fixture = next(root.glob("*tests/*fixtures/*mutations/*truncate-linear-stage/*/*mutation/*.json"))
expected_result = json.loads(undo_fixture.read_text())["UnsealLinearResult"]["expectedResult"]
expected_tail = json.loads(truncate_fixture.read_text())["TruncateLinearStage"]["expectedTail"]


def block(source, signature):
    start = source.index(signature)
    opening = source.index("{", start)
    level = 1
    end = opening + 1
    while level:
        level += (source[end] == "{") - (source[end] == "}")
        end += 1
    return source[start:end]

def point(values):
    return "[" + ",".join(repr(float(n)) for n in values) + "]"

def key(row):
    return f'Nest2dInstanceKey {{ part_id: {json.dumps(row["partId"])}.into(), copy: {row["copy"]} }}'

with sqlite3.connect(":memory:") as db:
    db.execute("create table stage(source text, placements integer, unplaced integer, p integer default 0, u integer default 0)")
    db.execute("create table saved(source text not null)")
    db.execute("insert into stage(source,placements,unplaced) values (?,2,1)", (stored["source"],))
    append = "update stage set p=p+?,u=u+? where source=? and p=? and u=? and p+?<=placements and u+?<=unplaced"
    seal = "insert into saved select source from stage where source=? and p=placements and u=unplaced"
    assert db.execute(seal, (stored["source"],)).rowcount == 0
    assert db.execute(append, (1, 1, stored["source"], 0, 0, 1, 1)).rowcount == 1
    assert db.execute(append, (1, 1, stored["source"], 0, 0, 1, 1)).rowcount == 0
    assert db.execute(seal, (stored["source"],)).rowcount == 0
    assert db.execute(append, (1, 0, stored["source"], 1, 1, 1, 0)).rowcount == 1
    assert db.execute(seal, ("different",)).rowcount == 0
    assert db.execute(seal, (stored["source"],)).rowcount == 1

elements = ", ".join(
    f'Nest2dLinearElement {{ part_id:{json.dumps(row["partId"])}.into(), copy:{row["copy"]}, start:{point(row["start"])}, end:{point(row["end"])}, pinned_distance:None }}'
    for row in plan["elements"]
)
placements = ", ".join(
    f'Nest2dLinearPlacement {{ instance:{key(row["instance"])}, distance:{float(row["distance"])}, translation:{point(row["translation"])}, angle:{float(row["angle"])} }}'
    for row in result["placements"]
)
unplaced = ", ".join(map(key, result["unplaced"]))
schema_functions = chr(10).join(block(snapshot, name) for name in ("pub fn linear_source_identity", "pub fn linear_result_identity", "pub fn linear_result_parts_match", "pub fn linear_result_matches", "pub fn linear_batch_matches"))
validators = chr(10).join(block(validation, name) for name in ("fn positive(", "fn non_negative(", "fn identity(", "pub fn validate_linear(", "fn validate_linear_stage_relation(", "pub fn validate_linear_stage("))
mutation_types = chr(10).join(
    block((root / "🧬️schema/🧬️mutations" / leaf / "🦀️.rs").read_text(), f"pub struct {name}")
    for name, leaf in (("BeginLinearResult", "🏁️begin-linear-result"), ("AppendLinearResult", "📦️append-linear-result"), ("SealLinearResult", "🔒️seal-linear-result"), ("UnsealLinearResult", "↩️unseal-linear-result"), ("TruncateLinearStage", "✂️truncate-linear-stage"), ("ClearLinearStage", "🧹️clear-linear-stage"))
)
mutation_functions = chr(10).join(block(mutations, name) for name in ("fn refusal()", "pub fn begin(", "fn checked_append(", "pub fn append(", "pub fn seal(", "pub fn unseal(", "fn checked_truncate(", "pub fn truncate(", "pub fn clear("))
rust = ["repo", "tools", "exec", "--light", "rustup", "--", "run", "stable", "rustc"]
workspace = Path(__file__).resolve().parents[7]
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="linear-solution-", dir=generated) as work:
    work = Path(work)
    bindings = []
    for name, source in (
        ("semio_s_plugin_nest_foundation", next(engine.glob("*foundation/*.rs"))),
        ("semio_framework_hash", next(Path("🧰️framework").glob("*modules/*hash/*packages/*rust/*.rs"))),
    ):
        library = work / f"lib{name}.rlib"
        subprocess.run([*rust, "--edition=2021", "--crate-name", name, "--crate-type=rlib", str(source.resolve()), "-o", str(library)], cwd=workspace, check=True)
        bindings.extend(["--extern", f"{name}={library}"])
    engine_source = next(engine.glob("*linear/*.rs")).resolve()
    harness = work / "solution.rs"
    harness.write_text(f"""
extern crate self as semio_s_plugin_nest_engine;
pub mod foundation {{ pub use semio_s_plugin_nest_foundation::*; }}
#[path = {json.dumps(str(engine_source), ensure_ascii=False)}] pub mod linear;
use std::collections::{{BTreeMap, BTreeSet}};
type Nest2dPoint = [f64;2];
#[derive(Clone, Debug, PartialEq, Eq, Ord, PartialOrd)] pub struct Nest2dInstanceKey {{ pub part_id: String, pub copy: u32 }}
#[derive(Clone, Debug, PartialEq)] pub struct Nest2dLinearElement {{ pub part_id: String, pub copy: u32, pub start: [f64;2], pub end: [f64;2], pub pinned_distance: Option<f64> }}
#[derive(Clone, Debug, PartialEq)] pub struct Nest2dLinearSnapshot {{ pub curve: Vec<[f64;2]>, pub elements: Vec<Nest2dLinearElement>, pub gap: f64 }}
#[derive(Clone, Debug, PartialEq)] pub struct Nest2dLinearPlacement {{ pub instance: Nest2dInstanceKey, pub distance: f64, pub translation: [f64;2], pub angle: f64 }}
#[derive(Clone, Debug, Default, PartialEq)] pub struct Nest2dLinearResult {{ pub placements: Vec<Nest2dLinearPlacement>, pub unplaced: Vec<Nest2dInstanceKey> }}
#[derive(Clone)] pub struct Nest2dStoredLinearResult {{ pub run_id: String, pub source: String, pub result: Nest2dLinearResult }}
#[derive(Clone)] pub struct Nest2dLinearResultStage {{ pub run_id: String, pub source: String, pub placement_total: u32, pub unplaced_total: u32, pub result: Nest2dLinearResult }}
#[derive(Clone)] pub struct Rules {{ pub linear: Option<Nest2dLinearSnapshot> }}
#[derive(Clone)] pub struct Nest2dSnapshot {{ pub unrelated: u32, pub rules: Rules, pub linear_result: Option<Nest2dStoredLinearResult>, pub linear_stage: Option<Nest2dLinearResultStage> }}
#[derive(Debug)] pub struct Nest2dRefusal;
impl Nest2dRefusal {{ fn new(_: &str, _: &str, _: &str, _: &str) -> Self {{ Self }} }}
fn invalid(_: &str, _: &str, _: &str) -> Nest2dRefusal {{ Nest2dRefusal }}
fn validate_snapshot(snapshot: &Nest2dSnapshot) -> Result<(), Nest2dRefusal> {{
    if let Some(plan) = &snapshot.rules.linear {{ validate_linear(plan)?; }}
{linear_admission}
    Ok(())
}}

mod inferences {{ pub mod linear {{
  pub use crate::Nest2dLinearResult;
  pub fn idle_preview(_: &crate::Nest2dLinearSnapshot) -> Option<std::sync::Arc<Nest2dLinearResult>> {{ None }}
}} }}
{schema_functions}
{validators}
{mutation_types}
{mutation_functions}
{block(scene, 'pub fn linear_preview')}
fn main() {{
    let plan = Nest2dLinearSnapshot {{ curve: vec![{", ".join(map(point, plan["curve"]))}], elements: vec![{elements}], gap: {float(plan["gap"])} }};
    let source = linear_source_identity(&plan);
    assert_eq!(source, {json.dumps(stored["source"])});
    let result = Nest2dLinearResult {{ placements: vec![{placements}], unplaced: vec![{unplaced}] }};
    assert!(linear_result_matches(&plan, &result));
    let base = Nest2dSnapshot {{ unrelated: 0, rules: Rules {{ linear: Some(plan) }}, linear_result: None, linear_stage: None }};
    let run_id = "fixture".to_string();
    let staged = begin(&BeginLinearResult {{ run_id: run_id.clone(), source: source.clone(), placements: 2, unplaced: 1 }}, &base).unwrap();
    let seal_op = SealLinearResult {{ run_id: run_id.clone(), source: source.clone() }};
    assert!(linear_preview(&staged, None).is_none());
    assert!(seal(&seal_op, &staged).is_err());
    let first = AppendLinearResult {{ run_id: run_id.clone(), source: source.clone(), placement_offset: 0, unplaced_offset: 0, placements: result.placements[..1].to_vec(), unplaced: result.unplaced.clone() }};
    let gap = AppendLinearResult {{ run_id: run_id.clone(), source: source.clone(), placement_offset: 0, unplaced_offset: 0, placements: result.placements[1..].to_vec(), unplaced: Vec::new() }};
    assert!(append(&gap, &staged).is_err());
    let partial = append(&first, &staged).unwrap();
    let mut invalid_prefix = partial.clone();
    invalid_prefix.linear_stage.as_mut().unwrap().result.placements[0] = result.placements[1].clone();
    assert!(validate_snapshot(&invalid_prefix).is_err());
    assert!(append(&first, &partial).is_err());
    assert!(seal(&seal_op, &partial).is_err());
    let second = AppendLinearResult {{ run_id, source, placement_offset: 1, unplaced_offset: 1, placements: result.placements[1..].to_vec(), unplaced: Vec::new() }};
    let staged = append(&second, &partial).unwrap();
    let mut stale = staged.clone();
    stale.rules.linear.as_mut().unwrap().gap = 0.1;
    assert!(seal(&seal_op, &stale).is_err());
    let mut installed = seal(&seal_op, &staged).unwrap();
    assert!(installed.linear_stage.is_none());
    assert_eq!(linear_preview(&installed, None).as_deref(), Some(&result));
    assert!(validate_snapshot(&installed).is_ok());
    let mut forged = installed.clone();
    forged.linear_result.as_mut().unwrap().result.placements[0].translation[1] += 20.0;
    assert!(validate_snapshot(&forged).is_err());

    let mut changed_elsewhere = installed.clone();
    changed_elsewhere.unrelated = 7;
    let checksum = linear_result_identity(&result.placements, &result.unplaced);
    assert_eq!(checksum, {json.dumps(expected_result)});
    let mut signed_zero = result.clone();
    signed_zero.placements[0].translation[1] = -0.0;
    assert_eq!(linear_result_identity(&signed_zero.placements, &signed_zero.unplaced), checksum);
    assert_eq!(linear_result_identity(&result.placements[1..], &[]), {json.dumps(expected_tail)});

    let refused = UnsealLinearResult {{ run_id: "different".into(), source: seal_op.source.clone(), previous: None, expected_result: checksum.clone() }};
    assert!(unseal(&refused, &changed_elsewhere).is_err());
    let rollback = UnsealLinearResult {{ run_id: seal_op.run_id.clone(), source: seal_op.source.clone(), previous: None, expected_result: checksum }};
    let mut different = changed_elsewhere.clone();
    let rod = &mut different.linear_result.as_mut().unwrap().result.placements[1];
    rod.distance += 0.5;
    rod.translation[0] += 0.5;
    assert!(validate_snapshot(&different).is_ok());
    assert!(unseal(&rollback, &different).is_err());
    let reopened = unseal(&rollback, &changed_elsewhere).unwrap();
    assert_eq!(reopened.unrelated, 7);
    assert!(reopened.linear_result.is_none());
    assert!(clear(&ClearLinearStage {{ run_id: seal_op.run_id.clone(), source: seal_op.source.clone() }}, &reopened).is_err());
    let edit = TruncateLinearStage {{ run_id: seal_op.run_id.clone(), source: seal_op.source.clone(), placement_offset: 1, unplaced_offset: 1, expected_placements: 2, expected_unplaced: 1, expected_tail: linear_result_identity(&result.placements[1..], &[]) }};
    let mut different = reopened.clone();
    let rod = &mut different.linear_stage.as_mut().unwrap().result.placements[1];
    rod.distance += 0.5;
    rod.translation[0] += 0.5;
    assert!(truncate(&edit, &different).is_err());
    let non_suffix = TruncateLinearStage {{ run_id: seal_op.run_id.clone(), source: seal_op.source.clone(), placement_offset: 2, unplaced_offset: 0, expected_placements: 2, expected_unplaced: 1, expected_tail: linear_result_identity(&[], &result.unplaced) }};
    assert!(truncate(&non_suffix, &reopened).is_err());
    let partial = truncate(&edit, &reopened).unwrap();
    let empty = truncate(&TruncateLinearStage {{ run_id: seal_op.run_id.clone(), source: seal_op.source.clone(), placement_offset: 0, unplaced_offset: 0, expected_placements: 1, expected_unplaced: 1, expected_tail: linear_result_identity(&result.placements[..1], &result.unplaced) }}, &partial).unwrap();
    let cleared = clear(&ClearLinearStage {{ run_id: seal_op.run_id.clone(), source: seal_op.source.clone() }}, &empty).unwrap();
    assert_eq!(cleared.unrelated, 7);
    assert!(cleared.linear_stage.is_none());

    installed.rules.linear.as_mut().unwrap().gap = 0.1;
    assert!(linear_preview(&installed, None).is_none());
}}
""")
    binary = work / "solution"
    subprocess.run([*rust, "--edition=2021", "-Awarnings", *bindings, str(harness), "-o", str(binary)], cwd=workspace, check=True)
    subprocess.run([str(binary)], check=True)
print("Actual plan identity, begin, append, seal, guarded undo and saved-frame selection passed. SQLite independently checked transaction guards.")
