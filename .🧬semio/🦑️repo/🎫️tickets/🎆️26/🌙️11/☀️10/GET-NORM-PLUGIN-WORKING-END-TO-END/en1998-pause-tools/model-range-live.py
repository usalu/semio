"""Range check of EN 1998: build.py <✳️any folder> <fields.json>; every edit must match exactly once."""
import json,re,sys,pathlib
S=pathlib.Path(sys.argv[1]); F=json.load(open(sys.argv[2]))
camel=lambda s: re.sub(r'_(.)',lambda m:m[1].upper(),s)
def once(rel,*pairs):
    p=S/rel; t=p.read_text(encoding='utf8')
    for a,b in pairs:
        assert t.count(a)==1,(rel,t.count(a),a[:90]); t=t.replace(a,b)
    p.write_text(t,encoding='utf8')
TOP=[('En1998Building','b','buildings'),('En1998Bridge','r','bridges'),('En1998Assessment','r','assessments'),('En1998Silo','r','silos'),('En1998Tank','r','tanks'),('En1998Foundation','r','foundations'),('En1998RetainingWall','r','retainingWalls'),('En1998Tower','r','towers'),('En1998SoilLayer','r','soilLayers'),('En1998Diaphragm','r','diaphragms'),('En1998Accelerogram','r','accelerograms'),('En1998Pier','r','piers'),('En1998Bearing','r','bearings'),('En1998Joint','r','joints'),('En1998Placement','r','placements'),('En1998TieBeam','r','tieBeams'),('En1998Slope','r','slopes'),('En1998IsolationSystem','r','isolationSystems'),('En1998PierBase','r','pierBases'),('En1998CriticalRegion','r','criticalRegions')]
snake=lambda s: re.sub(r'([A-Z])',lambda m:'_'+m[1].lower(),s)
def call(n,var,path,ind):
    f=F[n]; pad=' '*ind
    return f'{pad}row!(visit, "{n}", {path}, {var}, [{" ".join(f["notNegative"])}], [{" ".join(f["signed"])}]);\n'
def path(col,var,parent=''):
    return f'|| format!("{parent}{col}[id={{}}]", {var}.id)'
body=call('En1998Site','document.site','|| "site".to_owned()',4)
for n,_,col in TOP:
    body+=f'    for r in &mut document.{snake(col)} {{\n'+call(n,'r',path(col,'r'),8)
    if n=='En1998Building':
        for m,c in(('En1998System','systems'),('En1998Member','members')):
            body+=f'        for s in &mut r.{c} {{\n'+call(m,'s',f'|| format!("buildings[id={{}}].{c}[id={{}}]", r.id, s.id)',12)+'        }\n'
        body+='        for s in &mut r.storeys {\n'+call('En1998Storey','s','|| format!("buildings[id={}].storeys[id={}]", r.id, s.id)',12)
        body+='            for v in &mut s.variables {\n'+call('En1998VariableAction','v','|| format!("buildings[id={}].storeys[id={}].variables[id={}]", r.id, s.id, v.id)',16)+'            }\n        }\n'
    if n in('En1998Bridge','En1998Tower'):
        body+='        for v in &mut r.variables {\n'+call('En1998VariableAction','v',f'|| format!("{col}[id={{}}].variables[id={{}}]", r.id, v.id)',12)+'        }\n'
    body+='    }\n'
MODULE='''//! 🎚️ The range of numbers and counts the EN 1998 model covers: mutations and readers accept every value, so one that means nothing or lies beyond the model is reported under its field and never reaches a formula.

use crate::bridge::MOST_SUPPORTS;
use crate::part_1::MOST_STOREYS;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Remedy, SubjectRef};

/// 🔝️ The largest magnitude of any entered number, in its own unit: a bound of this model, not of the standard.
pub const LARGEST: f64 = 1.0e18;

/// 🔢️ One number of a document row: the schema definition, the row, the field in the spelling of the code and whether a negative value has a meaning.
pub struct Number<'a> {
    pub definition: &'static str,
    pub row: &'a dyn Fn() -> String,
    pub field: &'static str,
    pub signed: bool,
    pub value: &'a mut f64,
}

macro_rules! row {
    ($visit:ident, $definition:literal, $path:expr, $row:expr, [$($unsigned:ident)*], [$($signed:ident)*]) => {{
        let path = $path;
        $($visit(Number { definition: $definition, row: &path, field: stringify!($unsigned), signed: false, value: &mut $row.$unsigned });)*
        $($visit(Number { definition: $definition, row: &path, field: stringify!($signed), signed: true, value: &mut $row.$signed });)*
    }};
}

/// 🔢️ Visits every number of the document whose range the schema leaves open.
pub fn numbers(document: &mut En1998Snapshot, visit: &mut dyn FnMut(Number<'_>)) {
@@BODY@@}

/// 🔤️ The spelling of a field in the document.
pub fn camel(field: &str) -> String {
    let mut upper = false;
    field.chars().filter_map(|c| if c == '_' { upper = true; None } else if std::mem::take(&mut upper) { Some(c.to_ascii_uppercase()) } else { Some(c) }).collect()
}

/// 🚫️ An entry the evaluation does not use: its row and field, whether it is an input error or only beyond the model, and the reason and the instruction in English and German.
#[derive(Clone, Debug, PartialEq)]
pub struct Refused {
    pub row: String,
    pub field: String,
    pub status: CheckStatus,
    pub reason: LocalizedCopy,
    pub instruction: LocalizedCopy,
}

fn beyond(row: String, field: String, value: String, limit_en: &str, limit_de: &str) -> Refused {
    Refused {
        status: CheckStatus::UnverifiedBasis,
        reason: LocalizedCopy::new(format!("{field} = {value} is outside the range of our model ({limit_en}), a limit of the model and not of the standard."), format!("{field} = {value} liegt außerhalb des Bereichs unseres Modells ({limit_de}), einer Grenze des Modells und nicht der Norm.")),
        instruction: LocalizedCopy::new(format!("Enter {field} within the range: {limit_en}."), format!("{field} innerhalb des Bereichs eingeben: {limit_de}.")),
        row,
        field,
    }
}

fn error(row: String, field: String, value: String, rule_en: &str, rule_de: &str) -> Refused {
    Refused {
        status: CheckStatus::Fail,
        reason: LocalizedCopy::new(format!("{field} = {value} is not allowed: it must be {rule_en}."), format!("{field} = {value} ist nicht zulässig: der Wert muss {rule_de} sein.")),
        instruction: LocalizedCopy::new(format!("Enter {field} {rule_en}."), format!("{field} {rule_de} eingeben.")),
        row,
        field,
    }
}

fn judge(number: &Number<'_>) -> Option<Refused> {
    let value = *number.value;
    let (row, field) = (|| (number.row)(), || camel(number.field));
    if value.is_nan() {
        Some(error(row(), field(), "NaN".into(), "a number", "eine Zahl"))
    } else if value < 0.0 && !number.signed {
        Some(error(row(), field(), value.to_string(), "at least 0", "mindestens 0"))
    } else if value.abs() > LARGEST {
        Some(beyond(row(), field(), format!("{value:e}"), "at most 1e18 in magnitude", "Betrag höchstens 1e18"))
    } else {
        None
    }
}

/// 🧹️ The document as the evaluation uses it, every refused number standing at 0 (not entered), with the refused entries.
pub fn usable(document: &En1998Snapshot) -> (En1998Snapshot, Vec<Refused>) {
    let (mut used, mut refused) = (document.clone(), Vec::new());
    numbers(&mut used, &mut |number| {
        if let Some(entry) = judge(&number) {
            refused.push(entry);
            *number.value = 0.0;
        }
    });
    let count = |row: String, field: &str, count: usize, most: usize| (count > most).then(|| beyond(row, field.to_owned(), count.to_string(), &format!("at most {most} rows"), &format!("höchstens {most} Zeilen")));
    refused.extend(document.buildings.iter().filter_map(|b| count(format!("buildings[id={}]", b.id), "storeys", b.storeys.len(), MOST_STOREYS)));
    for bridge in &used.bridges {
        let piers: Vec<_> = used.piers.iter().filter(|p| p.bridge_id == bridge.id).collect();
        let abutments = used.bearings.iter().filter(|b| b.bridge_id == bridge.id && !piers.iter().any(|p| p.id == b.pier_id));
        let lines: Vec<_> = piers.iter().map(|p| ("piers", &p.id, p.x_m)).chain(abutments.map(|b| ("bearings", &b.id, b.x_m))).collect();
        refused.extend(count(format!("bridges[id={}]", bridge.id), "supports", lines.len(), MOST_SUPPORTS));
        let length = bridge.deck_length_m;
        refused.extend(lines.into_iter().filter(|(_, _, x)| length > 0.0 && !crate::bridge::on_deck(*x, length)).map(|(collection, id, x)| {
            error(format!("{collection}[id={id}]"), "xM".into(), x.to_string(), &format!("between 0 and the deck length {length}"), &format!("zwischen 0 und der Überbaulänge {length}"))
        }));
    }
    (used, refused)
}

/// 🚫️ One check per refused entry: failing for an input error, open beyond the range of the model.
pub fn checks(refused: Vec<Refused>, annex: AnnexChoice) -> Vec<CheckResult> {
    refused
        .into_iter()
        .map(|Refused { row, field, status, reason, instruction }| {
            let path = format!("{row}.{field}");
            let subject = SubjectRef::new(&row, &path, LocalizedCopy::new(format!("{field} of {row}"), format!("{field} von {row}")));
            CheckResult::assess(format!("en1998.integrity.range.{path}"), "EN 1998 integrity", ClauseId::new("EN 1998", "§2", "bound"), subject.clone(), LocalizedCopy::new("Input within the range of the model", "Eingabe im Bereich des Modells"))
                .annex(annex)
                .evidence_only(status)
                .explanation(reason)
                .remedy(Remedy::advisory(subject, instruction))
                .build()
        })
        .collect()
}
'''
d=S/'🧬️schema/🕳️inputs/🎚️model-range'; d.mkdir(exist_ok=True)
(d/'🦀️.rs').write_text(MODULE.replace('@@BODY@@',body),encoding='utf8')
fx=S/'🧬️schema/🧪️tests/🧫️fixtures/🎚️number-ranges'; fx.mkdir(parents=True,exist_ok=True)
(fx/'🔣️.json').write_text(json.dumps({n:{k:sorted(map(camel,v)) for k,v in F[n].items()} for n in sorted(F)},indent=2,ensure_ascii=False)+'\n',encoding='utf8')
once('🧬️schema/🕳️inputs/🦀️.rs',('pub mod bounds;\n','pub mod bounds;\n\n#[path = "🎚️model-range/🦀️.rs"]\npub mod model_range;\n'))
once('🧬️schema/💡️inferences/🌍️full-seismic-check/🦀️.rs',
 ('    let mut report = CheckReport::default();\n    let annex_params = match resolve_annex(document) {','    let mut report = CheckReport::default();\n    let entered = document;\n    let (used, refused) = semio_s_artifact_norm_en1998_schema::inputs::model_range::usable(entered);\n    let document = &used;\n    let annex_params = match resolve_annex(document) {'),
 ('    push_referential_integrity(&mut report, document, annex);\n','    push_referential_integrity(&mut report, entered, annex);\n    semio_s_artifact_norm_en1998_schema::inputs::model_range::checks(refused, annex).into_iter().for_each(|check| report.push(check));\n'))
f='🧬️schema/📐️formulas/🦀️.rs'
once(f,('    /// 🧮 Shear building eigenproblem (K - ω²M)φ = 0 solved by cyclic Jacobi on M^-½ K M^-½; returns (periods [s] ascending, mode shapes φ[mode][storey]).\n','    /// 🔝️ The most storeys the modal analysis covers: a bound of this model, not of the standard.\n    pub const MOST_STOREYS: usize = 200;\n\n    /// 🧮 Shear building eigenproblem (K - ω²M)φ = 0 solved by cyclic Jacobi on M^-½ K M^-½; returns (periods [s] ascending, mode shapes φ[mode][storey]), empty above [`MOST_STOREYS`].\n'),
 ('        let n = masses_kg.len();\n        let mut a = vec![vec![0.0; n]; n];\n','        let n = masses_kg.len();\n        if n > MOST_STOREYS {\n            return (Vec::new(), Vec::new());\n        }\n        let mut a = vec![vec![0.0; n]; n];\n'))
once('🧬️schema/🌉️bridge/🦀️.rs',
 ('pub const DAMPING: f64 = 0.05;\n','pub const DAMPING: f64 = 0.05;\n/// 🔝️ The most piers and bearings of one bridge the spectrum analysis covers: a bound of this model, not of the standard.\npub const MOST_SUPPORTS: usize = 200;\n\n/// 📍️ Whether a support at `x_m` stands under a deck of `length_m`.\npub fn on_deck(x_m: f64, length_m: f64) -> bool {\n    (-1.0e-6..=length_m + 1.0e-6).contains(&x_m)\n}\n'),
 ('fn nodes_of(length_m: f64, xs: &[f64])','fn nodes_of(start_m: f64, length_m: f64, xs: &[f64])'),
 ('.chain([0.0, length_m]).collect();','.chain([start_m, start_m + length_m]).collect();'),
 ('fn deck_modes(mass_kg: f64, length_m: f64,','fn deck_modes(mass_kg: f64, start_m: f64, length_m: f64,'),
 ('    let (nodes, support_nodes) = nodes_of(length_m, xs);\n','    if xs.len() > MOST_SUPPORTS || !xs.iter().all(|x| on_deck(x - start_m, length_m)) {\n        return None;\n    }\n    let (nodes, support_nodes) = nodes_of(start_m, length_m, xs);\n'),
 ('    let length = if length_m > 0.0 { length_m } else { xs.iter().copied().fold(f64::MIN, f64::max) - xs.iter().copied().fold(f64::MAX, f64::min) };\n    let modes = deck_modes(mass_kg, length,','    let (first, last) = (xs.iter().copied().fold(f64::MAX, f64::min), xs.iter().copied().fold(f64::MIN, f64::max));\n    let (start, length) = if length_m > 0.0 { (0.0, length_m) } else { (first, last - first) };\n    let modes = deck_modes(mass_kg, start, length,'))
g='🎬️scene/🌍️geotechnical/🦀️.rs'; p=S/g; t=p.read_text(encoding='utf8')
old='    let depths: Vec<f64> = (1..=((total / DEPTH_STEP).ceil() as usize)).map(|i| (i as f64 * DEPTH_STEP).min(total)).collect();\n'
assert t.count(old)==2; t=t.replace(old,'    let depths = sampled_depths(total);\n')
old='    let depths: Vec<f64> = (1..=(bottom / DEPTH_STEP) as usize).map(|i| i as f64 * DEPTH_STEP).collect();\n'
assert t.count(old)==1; t=t.replace(old,'    let depths = sampled_depths((bottom / DEPTH_STEP).floor() * DEPTH_STEP);\n')
old='const SURFACE_STEPS: usize = 40;\n'; assert t.count(old)==1; t=t.replace(old,'const MOST_DEPTHS: usize = 400;\n'+old)
old='fn axis(en: &str, de: &str,'; assert t.count(old)==1
t=t.replace(old,'/// 🪜️ The sampled depths down to `bottom_m`: one per [`DEPTH_STEP`], evenly wider below a profile that would need more than [`MOST_DEPTHS`], so that the whole depth is always drawn.\npub(super) fn sampled_depths(bottom_m: f64) -> Vec<f64> {\n    let step = DEPTH_STEP.max(bottom_m / MOST_DEPTHS as f64);\n    (1..=((bottom_m / step).ceil() as usize).min(MOST_DEPTHS)).map(|i| (i as f64 * step).min(bottom_m)).collect()\n}\n\n'+old)
p.write_text(t,encoding='utf8')
def new(rel,text):
    p=S/rel; p.parent.mkdir(parents=True,exist_ok=True); p.write_text(text,encoding='utf8')
new('🧬️schema/🧪️tests/🎚️model-range/🦀️.rs','''//! 🎚️ The range of the entered numbers and counts: every open number is listed, a refused one is named and never used, and no value stalls or crashes the evaluation.

use crate::schema_compliance::{family_any_dir, find};
use semio_s_artifact_norm_en1998_inferences as inferences;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;
use semio_s_artifact_norm_en1998_schema::inputs::model_range::{camel, numbers, usable, LARGEST};
use semio_s_artifact_norm_en1998_schema::{bridge, part_1};
use semio_s_plugin_norm_compliance::CheckStatus;
use std::collections::{BTreeMap, BTreeSet};

fn read(path: &str) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(family_any_dir().join(path)).expect("committed file")).expect("JSON")
}

fn documents() -> Vec<En1998Snapshot> {
    ["isolation-fail", "seismic-forgotten-entries"].into_iter().map(|name| serde_json::from_value(read(&format!("🧪️tests/🧫️fixtures/🚦️check-outcome/{name}/🔣️.json"))).expect("snapshot")).collect()
}

type Roster = BTreeMap<String, (BTreeSet<String>, BTreeSet<String>)>;

fn names(rule: &serde_json::Value) -> BTreeSet<String> {
    rule.as_array().expect("names").iter().map(|name| name.as_str().expect("name").to_owned()).collect()
}

#[test]
fn every_number_the_schema_leaves_open_has_a_sign_in_the_shared_roster_and_in_the_code() {
    let roster: Roster = read("🧬️schema/🧪️tests/🧫️fixtures/🎚️number-ranges/🔣️.json").as_object().expect("definitions").iter().map(|(name, rule)| (name.clone(), (names(&rule["notNegative"]), names(&rule["signed"])))).collect();
    let mut code = Roster::new();
    for mut document in documents() {
        numbers(&mut document, &mut |n| {
            let (unsigned, signed) = code.entry(n.definition.to_owned()).or_default();
            if n.signed { signed } else { unsigned }.insert(camel(n.field));
        });
    }
    assert_eq!(code, roster);
    let bounds = ["minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum"];
    let schema = read("🧬️schema/📸️snapshot/🔣️.json");
    let open: BTreeMap<String, BTreeSet<String>> = schema["$defs"]
        .as_object()
        .expect("definitions")
        .iter()
        .filter(|(name, _)| name.starts_with("En1998"))
        .map(|(name, body)| (name.clone(), body["properties"].as_object().into_iter().flatten().filter(|(_, rule)| rule["type"] == "number" && bounds.iter().all(|b| rule[*b].is_null())).map(|(field, _)| field.clone()).collect::<BTreeSet<_>>()))
        .filter(|(_, fields)| !fields.is_empty())
        .collect();
    assert_eq!(roster.into_iter().map(|(name, (unsigned, signed))| (name, unsigned.into_iter().chain(signed).collect())).collect::<BTreeMap<_, BTreeSet<_>>>(), open);
}

#[test]
fn a_refused_number_is_named_with_its_row_and_stands_at_zero() {
    for document in documents() {
        assert!(usable(&document).1.is_empty(), "the example is within the range");
        for (value, unsigned, signed) in [(-1.0, Some(CheckStatus::Fail), None), (f64::NAN, Some(CheckStatus::Fail), Some(CheckStatus::Fail)), (10.0 * LARGEST, Some(CheckStatus::UnverifiedBasis), Some(CheckStatus::UnverifiedBasis)), (f64::INFINITY, Some(CheckStatus::UnverifiedBasis), Some(CheckStatus::UnverifiedBasis)), (0.0, None, None)] {
            let (mut changed, mut expected) = (document.clone(), Vec::new());
            numbers(&mut changed, &mut |n| {
                *n.value = value;
                expected.extend((if n.signed { signed } else { unsigned }).map(|status| ((n.row)(), camel(n.field), status)));
            });
            let (mut used, refused) = usable(&changed);
            let numeric: Vec<_> = refused.iter().filter(|r| r.field != "xM" || r.status != CheckStatus::Fail || value.is_nan()).map(|r| (r.row.clone(), r.field.clone(), r.status)).collect();
            assert_eq!(numeric, expected, "{value}");
            assert!(refused.iter().all(|r| r.reason.en.contains(&r.field) && r.reason.de.contains(&r.field) && r.reason.en != r.reason.de && r.instruction.en != r.instruction.de));
            if unsigned.is_some() && signed.is_some() {
                numbers(&mut used, &mut |n| assert_eq!(*n.value, 0.0, "{}.{}", (n.row)(), n.field));
            }
        }
    }
}

#[test]
fn no_entered_value_stalls_or_crashes_the_evaluation_and_a_refused_one_never_passes() {
    for document in documents() {
        let mut definitions = BTreeSet::new();
        numbers(&mut document.clone(), &mut |n| _ = definitions.insert(n.definition));
        for definition in definitions {
            for value in [0.0, -1.0, 1.0, 1.0e9, f64::MAX] {
                let mut changed = document.clone();
                numbers(&mut changed, &mut |n| if n.definition == definition { *n.value = value });
                let refused = usable(&changed).1;
                let report = inferences::evaluate(&changed);
                for entry in &refused {
                    let check = find(&report, &format!("en1998.integrity.range.{}.{}", entry.row, entry.field));
                    assert_eq!(check.status, entry.status, "{definition} {value}");
                    assert!(check.remedies.iter().any(|r| r.target.path == format!("{}.{}", entry.row, entry.field)), "{definition} {value}");
                }
            }
        }
    }
}

#[test]
fn a_building_or_bridge_with_too_many_rows_is_open_and_not_calculated() {
    let mut document = documents().remove(0);
    let storey = document.buildings[0].storeys[0].clone();
    document.buildings[0].storeys = (0..3000).map(|i| semio_s_artifact_norm_en1998_model::En1998Storey { id: format!("s{i}"), ..storey.clone() }).collect();
    let refused = usable(&document).1;
    assert_eq!(refused.iter().map(|r| (r.field.as_str(), r.status)).collect::<Vec<_>>(), [("storeys", CheckStatus::UnverifiedBasis)]);
    assert!(refused[0].reason.en.contains("3000") && refused[0].reason.de.contains("3000"));
    assert_eq!(part_1::shear_building_modes(&vec![1.0; 3000], &vec![1.0; 3000]), (Vec::new(), Vec::new()));
    assert_eq!(part_1::shear_building_modes(&vec![1.0; part_1::MOST_STOREYS], &vec![1.0; part_1::MOST_STOREYS]).0.len(), part_1::MOST_STOREYS);
}

#[test]
fn a_support_beside_the_deck_is_an_input_error_and_gives_no_deck_model() {
    let mut document = documents().remove(0);
    document.bridges[0].deck_length_m = 10.0;
    let id = document.bridges[0].id.clone();
    document.piers.iter_mut().filter(|p| p.bridge_id == id).for_each(|p| p.x_m = 1.0e9);
    let refused = usable(&document).1;
    assert!(refused.iter().any(|r| r.row.starts_with("piers") && r.field == "xM" && r.status == CheckStatus::Fail), "{refused:?}");
    document.bearings.iter_mut().filter(|b| !b.pier_id.is_empty()).for_each(|b| b.x_m = 1.0e9);
    assert_eq!(usable(&document).1.len(), refused.len(), "a bearing on a pier stands where its pier stands");
    let run = |length: f64, xs: &[f64]| bridge::analyse(bridge::Direction::Transverse, 9.0e5, length, 5.0e11, xs, &vec![1.0e8; xs.len()], &|_| 1.0, &|_| 1.0);
    assert!(run(10.0, &[0.0, 1.0e9]).is_none());
    assert!(run(10.0, &vec![5.0; bridge::MOST_SUPPORTS + 1]).is_none());
    let (at_origin, shifted) = (run(0.0, &[0.0, 40.0]).expect("deck"), run(0.0, &[100.0, 140.0]).expect("deck"));
    assert!((at_origin.periods_s[0] / shifted.periods_s[0] - 1.0).abs() < 1.0e-6, "a deck without a length spans its supports wherever they stand");
}
''')
new('🎬️scene/🧪️tests/🎚️model-range/🦀️.rs','''//! 🎚️ The scene and the diagrams of documents with values beyond any building: nothing stalls, nothing crashes and a deep soil profile is drawn to its end.

use super::scene::*;
use super::*;
use model::En1998Snapshot;
use schema::inputs::model_range::numbers;
use std::collections::BTreeSet;

fn documents() -> Vec<En1998Snapshot> {
    ["isolation-fail", "seismic-forgotten-entries"]
        .into_iter()
        .map(|name| {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../../🧪️tests/🧫️fixtures/🚦️check-outcome/{name}/🔣️.json"));
            serde_json::from_slice(&std::fs::read(path).expect("committed document")).expect("snapshot")
        })
        .collect()
}

fn draw(document: &En1998Snapshot) -> Vec<Diagram2d> {
    let report = semio_s_artifact_norm_en1998_inferences::check_full_seismic(document);
    let scene = project(&SceneInput { document, report: &report, placements: &[], revision: SceneRevision { document_seq: 1, report_seq: 1 } });
    let selection: Vec<EntityRef> = scene.entities.iter().map(|e| e.entity.clone()).collect();
    handles(document, &[], &selection);
    diagrams(document, &report, None)
}

#[test]
fn every_number_at_zero_negative_one_and_very_large_is_evaluated_and_drawn() {
    for document in documents() {
        let mut definitions = BTreeSet::new();
        numbers(&mut document.clone(), &mut |n| _ = definitions.insert(n.definition));
        for definition in definitions {
            for value in [0.0, -1.0, 1.0, 1.0e9, f64::MAX] {
                let mut changed = document.clone();
                numbers(&mut changed, &mut |n| if n.definition == definition { *n.value = value });
                draw(&changed);
            }
        }
    }
}

#[test]
fn a_deep_soil_profile_is_sampled_to_its_end_with_a_bounded_number_of_points() {
    let sampled = semio_s_artifact_norm_en1998_scene_analysis::geotechnical::sampled_depths;
    assert_eq!(sampled(2.2), [0.5, 1.0, 1.5, 2.0, 2.2]);
    for bottom in [0.0, 1.0, 199.9, 200.0, 1.0e9, 1.0e308] {
        let depths = sampled(bottom);
        assert!(depths.len() <= 400 && depths.windows(2).all(|w| w[0] < w[1]), "{bottom}");
        assert_eq!(depths.last().copied().unwrap_or(0.0), bottom);
    }
    assert!(sampled(f64::INFINITY).is_empty() && sampled(f64::NAN).is_empty());
}
''')
once('🎬️scene/🦀️.rs',('#[cfg(test)]\n#[path = "🧪️tests/🔬️live/🦀️.rs"]\nmod live_law;\n','#[cfg(test)]\n#[path = "🧪️tests/🔬️live/🦀️.rs"]\nmod live_law;\n\n#[cfg(test)]\n#[path = "🧪️tests/🎚️model-range/🦀️.rs"]\nmod model_range_law;\n'))
p=S/'🎬️scene/🌍️geotechnical/🦀️.rs'; p.write_text(p.read_text(encoding='utf8').replace('pub(super) fn sampled_depths','pub fn sampled_depths'),encoding='utf8')
if '--root' in sys.argv:
    p=S.parents[3]/'🦀️.rs'; t=p.read_text(encoding='utf8'); a='#[cfg(test)]\n#[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🏗️structures/🦀️.rs"]\nmod structures_tests;\n'
    assert t.count(a)==1; p.write_text(t.replace(a,a+a.replace('🏗️structures','🎚️model-range').replace('structures_tests','model_range_tests')),encoding='utf8')
