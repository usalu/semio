"""🔁️ Writes the test stage of the norm repair: the compile view of the first stage plus round-trip tests for every restored or hand-written text arm and protocol tag, and tests for C98-32, C98-65 and the German seasonal temperature function. Run again after the first stage changes."""
import glob,hashlib,json,os,re,shutil
repo='/Users/ueli/Documents/semio';home=os.path.expanduser('~/.local/share/semio/')
first,view,recovered,out=(home+n for n in ('norm-repair-stage-minimal','norm-repair-stage-minimal-compile','norm-lost-work-stage','norm-round-trip-stage'))
ARTIFACTS='✏️s/🔌️plugins/📕️norm/🗿️artifacts/';ANY='🏅️standards/🔖️1/🪆️subsets/✳️any/'
staged=json.load(open(first+'/stage.json'))['bases']
bases=dict(json.load(open(view+'/stage.json'))['bases']);content={}
def read(path):
    if path in content: return content[path]
    return open((first+'/tree/'+path) if path in staged else os.path.join(repo,path),encoding='utf-8').read()
def put(path,text):
    live=os.path.join(repo,path);content[path]=text
    bases[path]=hashlib.sha256(open(live,'rb').read()).hexdigest() if os.path.exists(live) else None
def mount(source,folder,module):
    declaration=f'\n#[cfg(test)]\n#[path = "{folder}/🦀️.rs"]\nmod {module};\n'
    if declaration not in read(source): put(source,read(source).rstrip('\n')+'\n'+declaration)

CODECS={
 '🫨️en1998':('En1998Mutation',['open-tank-shell-assessment','withdraw-tank-shell-assessment','document-tank-shell-section','withdraw-tank-shell-section','record-tank-shell-basis','record-tank-shell-roster-evidence']),
 '🏭️vdi3805':('Vdi3805Mutation',['change-limits','change-product-records']),
 '⚡️din18599':('Din18599Mutation',['change-zone-facade-daylight','change-zone-lighting-room-index','change-zone-occupancy-profile']),
 '🔩️en1993':('En1993Mutation',['change-case-entry-id','change-case-label-de','change-case-label-en','change-case-number','change-case-text','insert-case','remove-case']),
 '🌬️din16798':('Din16798Mutation',['change-zone-ventilation-effectiveness','change-zone-ventilation-effectiveness-reference','clear-zone-ventilation-effectiveness','clear-zone-ventilation-effectiveness-reference']),
 '📇️iso16757':('Iso16757Mutation',['remove-selection-constraint']),
}
for artifact,(enum,kinds) in CODECS.items():
    root=ARTIFACTS+artifact+'/'+ANY;binary=root+'🚪️io/💾️binary/🧬️mutations/';folder=binary+'🧪️tests/🔁️round-trip'
    put(binary+'📡️.protocol.semio',read(binary+'📡️.protocol.semio'))
    records=dict(re.findall(r'^record ([a-z0-9-]+) tag=(\d+)',read(binary+'📡️.protocol.semio'),re.M))
    rows=[]
    for kind in kinds:
        cases=sorted(c for c in glob.glob(os.path.join(repo,root,'🧪️tests/🧫️fixtures/🧬️mutations/*'+kind,'*','🔣️.mutation.json')) if re.sub(r'^[^a-z]+','',c.split('/')[-3])==kind)
        assert cases,(artifact,kind)
        for case in cases:
            path=os.path.relpath(case,repo);put(path,read(path));rows.append((kind,records[kind],os.path.relpath(path,folder)))
    put(folder+'/🔣️vectors.tsv','kind\ttag\tfixture\n'+''.join('\t'.join(r)+'\n' for r in rows))
    listed=''.join(f'    ("{k}", {t}, include_str!("{f}")),\n' for k,t,f in rows)
    put(folder+'/🦀️.rs',f'''//! 🔁️ Text and binary round trips of the mutations whose writer arm, parser arm or protocol record was restored or written by hand.

use super::*;
use protocol::{{OpBinary, OpText}};

const VECTORS: [(&str, u64, &str); {len(rows)}] = [
{listed}];

#[test]
fn restored_mutations_round_trip_through_text_and_binary() {{
    for (kind, tag, fixture) in VECTORS {{
        let operation: {enum} = semio_framework_pack_json::from_json_str(fixture, semio_framework_pack_json::JsonMemberPolicy::Reject).expect(kind);
        assert_eq!({enum}::parse_op(&operation.print_op()).expect(kind), operation, "{{kind}}");
        let bytes = operation.encode_op().expect(kind);
        let mut written = 0u64;
        for (index, byte) in bytes[1..].iter().enumerate() {{
            written |= u64::from(byte & 0x7f) << (7 * index);
            if byte & 0x80 == 0 {{
                break;
            }}
        }}
        assert_eq!(written, tag, "{{kind}}");
        assert_eq!({enum}::decode_op(&bytes).expect(kind), operation, "{{kind}}");
    }}
}}
''')
    put(folder+'/🐍️.py','''"""🔮️ Independent check of the round-trip vectors: every kind has its record with that tag in the protocol file, tags are unique and every fixture is JSON."""
import csv,json,pathlib,re
here=pathlib.Path(__file__).parent
records=re.findall(r"^record ([a-z0-9-]+) tag=(\\d+)",(here/"../../📡️.protocol.semio").read_text(encoding="utf-8"),re.M)
assert len({tag for _,tag in records})==len(records)==len({kind for kind,_ in records}),"protocol records or tags are not unique"
with (here/"🔣️vectors.tsv").open(encoding="utf-8") as file:
    rows=list(csv.DictReader(file,delimiter="\\t"))
for row in rows:
    assert dict(records).get(row["kind"])==row["tag"],row
    json.loads((here/row["fixture"]).read_text(encoding="utf-8"))
print(f"{len(rows)} vectors agree with the protocol file")
''')
    mount(binary+'🦀️.rs','🧪️tests/🔁️round-trip','round_trip_tests')

catalogue=ARTIFACTS+'🫨️en1998/'+ANY+'🧬️schema/📐️formulas/📇️catalogue/'
put(catalogue+'🧪️tests/🧮️effective-frp/🦀️.rs','''//! 🧮️ C98-32 reports the corrected EN 1998-3 A.35 stress and the A.36 confinement parameter of the carbon-cap vector.

use super::*;

#[test]
fn effective_frp_case_matches_the_carbon_cap_vector() {
    let entry = design_case::entry::<En1998Cases>("C98-32").expect("effective FRP case");
    let mut case = design_case::seed::<En1998Cases>(&entry, "carbon-cap");
    case.values = case.values.with_text("effective_frp_basis", "confirmed").with_text("effective_frp_source", "record").with_text("effective_frp_material", "carbon")
        .with_number("effective_frp_width", 300.0).with_number("effective_frp_height", 400.0).with_number("effective_frp_radius", 20.0).with_number("effective_frp_thickness", 1.2)
        .with_number("effective_frp_modulus", 165000.0).with_number("effective_frp_strength", 3000.0).with_number("effective_frp_concrete", 30.0);
    let results = evaluate_design_case(&case, AnnexChoice::En);
    assert!((results[0].computed.value - 1331.55e6).abs() < 1e-3);
    assert!((results[1].computed.value - 0.160_575_066_666_666_65).abs() < 1e-12);
}
''')
mount(catalogue+'🦀️.rs','🧪️tests/🧮️effective-frp','effective_frp_tests')
unit=catalogue+'🧪️tests/🔬️unit/🦀️.rs'
if os.path.exists(recovered+'/tree/'+unit):
    put(unit,open(recovered+'/tree/'+unit,encoding='utf-8').read())

checks=ARTIFACTS+'🌬️din16798/'+ANY+'🧬️schema/💡️inferences/⚖️checks/'
put(checks+'📜️annex-parameters-and-parts/🧪️tests/🌡️german-dwelling/🦀️.rs','''//! 🌡️ The German dwelling design temperatures (DIN EN 16798-1 NA.1, Table NA.3) against the neutral vectors.

use crate::{AnnexChoice, ComfortCategory};
use semio_s_artifact_norm_din16798_model::{Din16798Snapshot, UnoccupiedVentilation, UnoccupiedVentilationOperation};

#[test]
fn german_dwelling_temperatures_match_the_vectors() {
    for row in include_str!("../../../🏠️zone-evaluation/german-residential-temperature.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\\t').collect();
        let number = |index: usize| fields[index].parse::<f64>().unwrap();
        let mut zone = Din16798Snapshot::compliant_office().zones[0].clone();
        zone.usage_type = fields[0].into();
        zone.comfort_model = fields[2].into();
        zone.metabolic_rate_met = number(3);
        zone.comfort_category = fields[4].into();
        zone.air_speed_m_s = number(7);
        zone.clothing_clo = number(8);
        zone.unoccupied_ventilation = Some(UnoccupiedVentilation { operation: UnoccupiedVentilationOperation::ResidentialReduced, assessed_area_m2: number(1), zone_volume_m3: 0.0, minutes_before_occupancy: 0.0, residential_design_rate_l_per_s_m2: 0.0, outdoor_air_m3_h: 0.0 });
        let category = match fields[4] {
            "I" => ComfortCategory::I,
            "II" => ComfortCategory::II,
            "III" => ComfortCategory::III,
            _ => ComfortCategory::IV,
        };
        let expected = fields[5].parse::<f64>().ok().zip(fields[6].parse::<f64>().ok());
        assert_eq!(crate::part_1::seasonal_design_temperatures_for_zone(AnnexChoice::De, &zone, category), expected, "{row}");
    }
}
''')
mount(checks+'📜️annex-parameters-and-parts/🦀️.rs','🧪️tests/🌡️german-dwelling','german_dwelling_tests')

for path in list(bases):
    for reference in re.findall(r'include_(?:str|bytes)!\(\s*"([^"]+)"',read(path)) if path.endswith('.rs') else []:
        target=os.path.normpath(os.path.join(os.path.dirname(path),reference))
        if target in staged and target not in bases: put(target,read(target))
shutil.rmtree(out,ignore_errors=True)
for path in bases:
    target=os.path.join(out,'tree',path);os.makedirs(os.path.dirname(target),exist_ok=True);open(target,'w',encoding='utf-8').write(read(path))
json.dump({"version":1,"id":"norm-round-trip-stage","lane":"agent","title":"norm: the compile view of the repair plus its round-trip and case tests","bases":bases,"deletes":[]},open(out+'/stage.json','w'),ensure_ascii=False,indent=1)
print(len(bases),'entries')
