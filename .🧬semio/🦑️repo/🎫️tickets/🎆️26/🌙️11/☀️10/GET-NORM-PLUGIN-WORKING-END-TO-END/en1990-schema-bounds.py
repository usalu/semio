import json,os,re,sys
from pathlib import Path
B={"":["designWorkingLifeYears","referencePeriodYears"],
"Member":"rdStr rdGeo rdStrAccidental rdGeoAccidental rdStrSeismic rdGeoSeismic rdEquStab rdEquDestab rdFat span deflectionLimitRatio deflectionLimitRatioW3 slsLimitChar slsLimitFreq slsLimitQp vibrationFrequency vibrationFrequencyMin frameHeight storeyHeight materialStrengthK materialConversionFactor materialPartialFactor materialDesignStrength nominalDimension designDimension memberAlphaCr secondOrderAnalysis".split(),
"BridgeSls":"deckAccelerationLimit deckTwistLimit bridgeDeflectionLimit trackGauge lineSpeed ballastDepth deckMass naturalFrequency basicWindSpeed dampingRatio".split(),
"FatigueSpectrum":"detailCategory stressRange cycles".split(),
"ReliabilityAnalysis":"resistanceMean resistanceSd actionSd secondActionSd".split(),
"TestSeries":"mean stdDev variationKnown conversionFactor required theoryVariation theoryMean".split(),
"FactorOverride":["value"]}
R=Path(sys.argv[1]); S=R/"🧬️schema"; write="--write" in sys.argv; out={}
ws=re.compile(r"\s*"); num=re.compile(r"-?\d+(\.\d+)?([eE][-+]?\d+)?|true|false|null"); dec=json.JSONDecoder()
def scan(t):
    spots=[]
    def val(i,path):
        i=ws.match(t,i).end(); c=t[i]
        if c=="{":
            i=ws.match(t,i+1).end()
            if t[i]=="}": return i+1
            while True:
                k0=i; k,i=dec.raw_decode(t,i); i=ws.match(t,i).end()+1; v0=i; i=val(i,path+(k,)); spots.append((path+(k,),k0,v0,i))
                i=ws.match(t,i).end()
                if t[i]=="}": return i+1
                i=ws.match(t,i+1).end()
        if c=="[":
            i=ws.match(t,i+1).end()
            if t[i]=="]": return i+1
            n=0
            while True:
                i=val(i,path+(n,)); n+=1; i=ws.match(t,i).end()
                if t[i]=="]": return i+1
                i=ws.match(t,i+1).end()
        if c=='"': return dec.raw_decode(t,i)[1]
        return num.match(t,i).end()
    val(0,()); return spots
def bound(p,wanted):
    t=p.read_text(); ins=[]
    for path,k0,v0,end in scan(t):
        if path[-1]=="type" and len(path)>=3 and path[-3]=="properties" and wanted(path[:-3],path[-2]) and "number" in t[v0:end]:
            gap=re.search(r"\s*$",t[:k0])[0]; colon=t[t.index(":",k0)+1:v0+1]; space=re.match(r"\s*",t[t.index(":",k0)+1:])[0]
            ins.append((end,f',{gap}"minimum":{space}0'))
    for at,s in reversed(ins): t=t[:at]+s+t[at:]
    json.loads(t)
    if ins: out[p]=t
    return len(ins)
def base(path): return path[-1] if path and path[-2:-1]==("$defs",) else ("" if not path else None)
print("snapshot",bound(S/"📸️snapshot/🔣️.json",lambda o,k:base(o) is not None and k in B.get(base(o),[])))
print("aggregate",bound(S/"🔣️.json",lambda o,k:base(o) is not None and k in B.get(base(o),[])))
def owner(o):
    b=base(o)
    if b is None: return None
    b=re.sub(r"^En1990|Patch$|Diff$|Delta$","",b); return b if b in B else ("" if b=="" else {"Reliability":"ReliabilityAnalysis","Fatigue":"FatigueSpectrum","Override":"FactorOverride"}.get(b))
print("diff",bound(S/"🔺️diff/🔣️.json",lambda o,k:owner(o) is not None and k in B[owner(o)]))
free="actionMean"; pre={"ChangeMember":"Member","ChangeBridge":"BridgeSls","ChangeFatigue":"FatigueSpectrum","ChangeReliability":"ReliabilityAnalysis","ChangeTest":"TestSeries","ChangeFactorOverride":"FactorOverride"}
n=0; un=[]
for p in sorted((S/"🧬️mutations").glob("*/🧬️schema/🔣️.json")):
    title=json.loads(p.read_text())["title"]; e=next((v for k,v in pre.items() if title.startswith(k)),"")
    n+=bound(p,lambda o,k:o==() and k.startswith("new") and k[3].lower()+k[4:] in B[e])
    n+=bound(p,lambda o,k:base(o) not in (None,"") and k in B.get(base(o),[])) if p not in out else 0
print("mutations",n)
for p,s in out.items():
    if write: p.write_text(s)
print("files",len(out))

def ed(p,*prs):
    s=p.read_text()
    for o,n in prs:
        assert s.count(o)==1,(p.name,s.count(o),o[:80]); s=s.replace(o,n)
    if write: p.write_text(s)
I=S/"💡️inferences"
sn=lambda k:re.sub(r"([A-Z])",lambda m:"_"+m[1].lower(),re.sub(r"W(\d)",r"W\1",k))
def rows(ks,v): return "\n".join(f'            ("{k}", {v}.{sn(k)}),' for k in ks)
T=[("Member","members","members","member","(member.label_en.as_str(), member.label_de.as_str())"),("BridgeSls","bridgeSls","bridge_sls","sls",'("Bridge serviceability", "Brücken-Gebrauchstauglichkeit")'),("FatigueSpectrum","fatigueSpectra","fatigue_spectra","bin",'("Fatigue spectrum", "Ermüdungskollektiv")'),("ReliabilityAnalysis","reliabilityAnalyses","reliability_analyses","analysis",'("Reliability analysis", "Zuverlässigkeitsanalyse")'),("TestSeries","testSeries","test_series","series",'("Test series", "Versuchsreihe")'),("FactorOverride","factorOverrides","factor_overrides","row",'("Factor override", "Überschreibung eines Beiwerts")')]
body="".join(f'''    for {v} in &document.{f} {{
        add("{d}", Some(("{t}", {v}.id.as_str())), {l}, &[
{rows(B[d],v)}
        ]);
    }}
''' for d,t,f,v,l in T)
mod=I/"📏️input-bounds/🦀️.rs"
code='''//! 📏️ Input bounds of the EN 1990 report: the snapshot schema declares `minimum: 0` for every number whose sign has no meaning, but mutations and readers accept every finite number. Each value below its bound fails here under its field name. See [`super`].

use super::*;

//#region 🔖️ComplianceReport
/// 📏️ One number of the document that must not be negative: the schema definition and field that bound it (an empty definition is the document itself), its value, its path, its check id and the label of its row.
pub struct InputBound {
    pub definition: &'static str,
    pub field: &'static str,
    pub value: f64,
    pub path: String,
    pub id: String,
    label: LocalizedCopy,
}

/// 🗂️ Every bounded number of the document in schema order.
pub fn input_bounds(document: &En1990Snapshot) -> Vec<InputBound> {
    let mut out = Vec::new();
    let mut add = |definition: &'static str, row: Option<(&str, &str)>, label: (&str, &str), fields: &[(&'static str, f64)]| {
        let (path, key) = row.map_or_else(Default::default, |(table, id)| (format!("{table}[id={id}]."), format!("{table}.{id}.")));
        out.extend(fields.iter().map(|&(field, value)| InputBound { definition, field, value, path: format!("{path}{field}"), id: format!("en1990.input.{key}{field}"), label: copy(label.0, label.1) }));
    };
    add("", None, ("Project", "Projekt"), &[
'''+rows(B[""],"document").replace("            (","        (")+'''
    ]);
'''+body+'''    out
}

/// 🚫️ Emits one failing check per number below its bound (or not finite); it compares nothing, so it carries no utilisation.
pub(super) fn push_input_bounds(report: &mut CheckReport, document: &En1990Snapshot) {
    for InputBound { field, value, path, id, label, .. } in input_bounds(document).into_iter().filter(|bound| !(bound.value.is_finite() && bound.value >= 0.0)) {
        report.push(missing_input(
            id,
            "EN 1990 input",
            ClauseId::new("EN 1990", "§1", "input"),
            copy(format!("Input {field} is 0 or greater"), format!("Eingabe {field} ist mindestens 0")),
            document.annex,
            CheckStatus::Fail,
            vec![(SubjectRef::new(document.project_id.clone(), path, label), copy(format!("Enter {field} as 0 or greater."), format!("{field} mit mindestens 0 eintragen.")))],
            copy(format!("{field} = {value} must be 0 or greater; the checks that read it are not valid."), format!("{field} = {value} muss mindestens 0 sein; die Nachweise, die den Wert lesen, sind nicht gültig.")),
        ));
    }
}
//#endregion 🔖️ComplianceReport
'''
if write: mod.parent.mkdir(exist_ok=True); mod.write_text(code)
ed(I/"🦀️.rs",('#[path = "🏗️ultimate-limit-state/🦀️.rs"]','#[path = "📏️input-bounds/🦀️.rs"]\npub mod input_bounds;\nuse input_bounds::push_input_bounds;\n\n#[path = "🏗️ultimate-limit-state/🦀️.rs"]'))
ed(I/"📋️compliance-evaluation/🦀️.rs",('''    if !admitted {
        return report;''','''    if globals {
        push_input_bounds(&mut report, document);
    }
    if !admitted {
        return report;'''))
ed(R/"🔮️oracles/🚦️check-outcome/🐍️.py",('def missing_inputs(doc):','''def below_bounds(doc):
    """📏️ The numbers below the lower bound of the snapshot schema, each a failing check named after its field."""
    schema = json.loads((pathlib.Path(__file__).resolve().parents[2] / "🧬️schema/📸️snapshot/🔣️.json").read_text(encoding="utf-8"))
    tables = [("", "", [doc])] + [(name, rule["items"].get("$ref", "").split("/")[-1], doc.get(name, [])) for name, rule in schema["properties"].items() if rule.get("type") == "array"]
    rows = {}
    for table, definition, items in tables:
        fields = (schema["$defs"].get(definition, {}) if table else schema).get("properties", {})
        bounded = [name for name, rule in fields.items() if rule.get("type") == "number" and rule.get("minimum") == 0]
        rows.update({f"en1990.input.{f'{table}.' + item['id'] + '.' if table else ''}{name}": "fail" for item in items for name in bounded if not item[name] >= 0})
    return rows


def missing_inputs(doc):'''),('    rows, kind = {}, doc["structureKind"]\n    decks = {}','    rows, kind = below_bounds(doc), doc["structureKind"]\n    decks = {}'))
fx=R/"🧪️tests/🧫️fixtures/🚦️check-outcome"; cand=[p for p in fx.glob("bridge-sls-pass/*.json")]; assert cand,list(fx.iterdir())[:3]
raw=cand[0].read_text(); d=json.loads(raw); m=d["members"][0]; b=d["bridgeSls"][0]
d["designWorkingLifeYears"]=-50.0; m["vibrationFrequencyMin"]=-3.0; b["trackGauge"]=-1.435
new=fx/"values-below-zero/🔣️.json"
if write: new.parent.mkdir(exist_ok=True); new.write_text(json.dumps(d,ensure_ascii=False,indent=2)+"\n")
Fe=R/"🧪️tests/🚦️check-outcome-en1990-1/🥒️.feature"; s=Fe.read_text(); last=[l for l in s.split("\n") if "-mis-" in l][-1]; n=max(int(x) for x in re.findall(r"-mis-(\d+)",s))
add=[f"      | fail-mis-{n+i+1:02d} | shared://🚦️check-outcome/values-below-zero/🔣️.json | en1990.input.{c} | fail | 0 | 1e-6 |" for i,c in enumerate(("designWorkingLifeYears",f"members.{m['id']}.vibrationFrequencyMin",f"bridgeSls.{b['id']}.trackGauge"))]
if write: Fe.write_text(s.replace(last,"\n".join([last]+add)))
t=I/"🧪️tests/🔬️compliance-report/🦀️.rs"
tests='''
/// 📏️ The documents that together hold a row of every definition with a bounded number.
fn bounded_documents() -> Vec<En1990Snapshot> {
    DOCS
}

/// 📏️ The bounds the report enforces are the lower bounds of the snapshot schema. The fixed count keeps two empty lists from agreeing.
#[test]
fn the_input_bounds_are_the_lower_bounds_of_the_snapshot_schema() {
    use std::collections::BTreeSet;
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../../📸️snapshot/🔣️.json")).expect("snapshot schema");
    let definitions = schema["$defs"].as_object().expect("definitions").iter().map(|(name, body)| (name.as_str(), body)).chain([("", &schema)]);
    let declared: BTreeSet<(String, String)> = definitions
        .flat_map(|(name, body)| body["properties"].as_object().into_iter().flatten().filter(|(_, rule)| rule["type"] == "number" && rule["minimum"].as_f64() == Some(0.0)).map(move |(field, _)| (name.to_owned(), field.clone())))
        .collect();
    let enforced: BTreeSet<(String, String)> = bounded_documents().iter().flat_map(input_bounds::input_bounds).map(|bound| (bound.definition.to_owned(), bound.field.to_owned())).collect();
    assert_eq!(declared.len(), 54);
    assert_eq!(enforced, declared);
}

#[test]
fn every_bounded_number_below_zero_fails_under_its_field_name() {
    for document in bounded_documents() {
        for bound in input_bounds::input_bounds(&document) {
            let mut value = serde_json::to_value(&document).expect("document");
            let (target, field) = match bound.path.rsplit_once("].") {
                Some((row, field)) => {
                    let (table, id) = row.split_once("[id=").expect("row path");
                    (value[table].as_array_mut().expect("table").iter_mut().find(|row| row["id"] == id).expect("row"), field)
                }
                None => (&mut value, bound.path.as_str()),
            };
            target[field] = (-1.0).into();
            let report = evaluate(&serde_json::from_value(value).expect("changed document"));
            let check = report.checks.iter().find(|check| check.id == bound.id).unwrap_or_else(|| panic!("{} is missing", bound.id));
            assert_eq!(check.status, CheckStatus::Fail, "{}", bound.id);
            assert!(check.explanation.en.contains(field) && check.explanation.de.contains(field), "{}: {:?}", bound.id, check.explanation);
        }
    }
}
'''
docs=[]; have=set()
for name in ("missing-inputs-building","bridge-sls-pass"): docs.append(f'missing_input_document("{name}")'); have|={k for k,v in json.loads((fx/name/"🔣️.json").read_text()).items() if v==[]}
over=next(p for p in R.glob("🧪️tests/🧫️fixtures/🚄️rail-and-overrides/override-psi0-de/*.json")); docs.append(f'serde_json::from_str(include_str!("../../../../{over.relative_to(R)}")).expect("document")')
if write: t.write_text(t.read_text().rstrip("\n")+"\n"+tests.replace("DOCS","vec!["+", ".join(docs)+"]"))
names={k for ks in B.values() for k in ks}-{"value"}
fixed=0
for p in [R/"🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json",R/"🎬️scene/🧪️tests/🧫️fixtures/📄️documents/📍️default/🔣️.json",*R.glob("🧪️tests/🧫️fixtures/🧬️mutations/*/✅apply/🔣️.*.json")]:
    q=p.read_text(); r=re.sub(r'("(?:'+"|".join(names)+r')"\s*:\s*)-(?=[\d.])',r"\1",q)
    if q!=r:
        fixed+=1
        if write: p.write_text(r)
print("fixtures corrected",fixed,"rows",add)
