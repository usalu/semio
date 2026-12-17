from pathlib import Path
import io,json,tarfile

base=Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798'); root=next(base.rglob('🧬️schema/🧬️mutations/🦀️.rs')).parent
rootrs=root/'🦀️.rs';rootjson=root/'🔣️.json';rootts=root/'🟦️.ts';text=next(base.rglob('📝️text/🧬️mutations/🦀️.rs'));binary=next(base.rglob('💾️binary/🧬️mutations/🦀️.rs'))
paths=(rootrs,rootjson,rootts,text,binary); before={p:p.read_bytes() for p in paths};stamps={p:p.stat().st_mtime_ns for p in paths};changes={};new={}
specs=[('📐️','change-envelope-pressure-test','ChangeEnvelopePressureTest','EnvelopePressureTestEvidence','envelope_pressure_test','clear_envelope_pressure_test','envelopePressureTest',64,'envelope-pressure-test','Change envelope pressure test','Gebäudedruckprüfung ändern'),('💨️','change-site-wind','ChangeSiteWind','SiteWindEvidence','site_wind','clear_site_wind','siteWind',65,'site-wind','Change site wind evidence','Standortwindnachweis ändern'),('🌀️','change-steady-pressure','ChangeSteadyPressure','SteadyPressureEvidence','steady_pressure','clear_steady_pressure','steadyPressure',66,'steady-pressure','Change steady pressure evidence','Nachweis zum stationären Druck ändern')]
mount='';imports='';doc=json.loads(before[rootjson]);assert json.dumps(doc,ensure_ascii=False,indent=2)+'\n'==before[rootjson].decode()
for emoji,slug,name,ty,field,clear,property_name,tag,entity,en,de in specs:
    folder=root/(emoji+slug); assert not folder.exists(),folder
    assert len(str((folder/'🧬️schema/🔣️.json').resolve()))<=256
    id='https://json.schemas.assets.semio-tech.com/s/norm/din16798/mutation/'+slug+'/schema.json'
    variant=next(v for v in doc['oneOf'] if name in v['properties']);payload=variant['properties'][name];assert payload['properties']['value']['$ref'].endswith('/properties/'+property_name)
    schema={'$schema':'http://json-schema.org/draft-07/schema#','$id':id,'title':name,**payload}
    descriptor={'schemaVersion':1,'owner':str(folder),'semanticKind':slug,'displayName':' '.join(x.title() for x in slug.split('-')),'emoji':emoji,'aggregateVariant':name,'payloadSchema':'🧬️schema/🔣️.json','textOpcode':None,'binaryTag':tag,'invertibility':'explicit-mutation','diffParticipation':'detect','outcomeClasses':['applied','no-op','rejected'],'composition':'atomic','requiredLanguageSurfaces':['rust','json-schema','text','binary']}
    source=f'''//! 📐️ `{slug}` replaces or clears one documented evidence record.
use super::*;

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct {name} {{ pub value: Option<semio_s_artifact_norm_din16798_model::{ty}> }}

impl<Op> protocol::MutationKind<Din16798Snapshot, Op> for {name} where Op: protocol::Mutation<Din16798Snapshot, Diff=Din16798Diff> + From<Self> {{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor {{ verb: "change", entity: "{entity}", kind: "{slug}", record: "{name}" }};
    fn label(&self) -> semio_ui_locale::LocalizedLabel {{ semio_ui_locale::LocalizedLabel::native("{en}", "{de}") }}
}}
impl<Op> protocol::ColdMutationKind<Din16798Snapshot, Op> for {name} where Op: protocol::ColdMutation<Din16798Snapshot, ReferenceDiff=Din16798Diff> + From<Self> {{
    fn diff(&self, base: &Din16798Snapshot) -> protocol::MutationOutcome<Din16798Diff> {{
        if base.{field} == self.value {{ return protocol::MutationOutcome::empty().warning("mutation.no-op", "unchanged"); }}
        protocol::MutationOutcome::new(Din16798Diff {{ {field}: self.value.clone(), {clear}: if self.value.is_none() {{ Some(true) }} else {{ None }}, ..Default::default() }})
    }}
    fn inverse(&self, base: &Din16798Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {{ Ok(vec![Op::from(Self {{ value: base.{field}.clone() }} )]) }}
}}
'''
    wire=f'''/** 📐️ Wire reader for `{name}`. */
import {{ normWireNullable, normWireObject, normWireRequired, type NormWireReader }} from "@semio-tech/norm-js/registry/contract";
import {{ type {ty}, parse{ty} }} from "../../../📸️snapshot/🟦️.ts";
export type {name} = {{ value: {ty} | null }};
export const parse{name}: NormWireReader<{name}> = normWireObject({{ value: normWireRequired(normWireNullable(parse{ty})) }});
'''
    new[folder/'🔣️.json']=json.dumps(descriptor,ensure_ascii=False,indent=2)+'\n';new[folder/'🦀️.rs']=source;new[folder/'🧬️schema/🔣️.json']=json.dumps(schema,ensure_ascii=False,indent=2)+'\n';new[folder/'🧬️schema/🟦️.ts']=wire
    variant['properties'][name]={'$ref':id};module=slug.replace('-','_');mount+=f'#[path = "{emoji}{slug}/🦀️.rs"]\nmod {module};\npub use {module}::{name};\n';imports+=f'import {{ type {name}, parse{name} }} from "./{emoji}{slug}/🧬️schema/🟦️.ts";\n'
s=before[rootrs].decode();start=s.index('macro_rules! evidence_mutation {');end=s.index('#[derive(Clone, Debug, PartialEq, dsl::Mutations',start);s=s[:start]+mount+'\n'+s[end:];changes[rootrs]=s;changes[rootjson]=json.dumps(doc,ensure_ascii=False,indent=2)+'\n'
s=before[rootts].decode();start=s.index('import {type SteadyPressureEvidence,');end=s.index('export type Din16798Mutation =',start);s=s[:start]+imports+s[end:];changes[rootts]=s
for p in (text,binary):
    s=before[p].decode()
    for _,_,name,*_ in specs:
        old='semio_s_artifact_norm_din16798_mutations::'+name;assert s.count(old)==1,(p,name,s.count(old));s=s.replace(old,'crate::'+name)
    changes[p]=s
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-pressure-leaf-pre-registration-20261213T2140Z.tar.gz');assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    for p,b in before.items():
        info=tarfile.TarInfo(str(p));info.size=len(b);info.mtime=p.stat().st_mtime;dest.addfile(info,io.BytesIO(b))
assert all(p.read_bytes()==b and p.stat().st_mtime_ns==stamps[p] for p,b in before.items()) and all(not p.exists() for p in new)
for p,s in new.items():p.parent.mkdir(parents=True,exist_ok=True);p.write_text(s)
for p,s in changes.items():p.write_text(s)
print('registered 3 real pressure mutation leaves, 12 new files, 5 updated owners',backup)
