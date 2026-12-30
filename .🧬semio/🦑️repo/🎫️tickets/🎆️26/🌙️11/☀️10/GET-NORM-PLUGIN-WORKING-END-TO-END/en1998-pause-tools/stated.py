import json,re,os,sys,glob
ROOT=sys.argv[1]; NORM='✏️s/🔌️plugins/📕️norm/'; EN='🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/'; A=f'{ROOT}/{NORM}🗿️artifacts/'; S=A+EN; V=A+'🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/'
rd=lambda p:open(p,encoding='utf-8').read()
def wr(p,t): os.makedirs(os.path.dirname(p),exist_ok=True); open(p,'w',encoding='utf-8').write(t)
def sub(t,a,b,n=1): assert t.count(a)==n,(t.count(a),a[:160]); return t.replace(a,b)
def ed(p,*s):
    t=rd(p)
    for a,b in s: t=sub(t,a,b)
    wr(p,t)
M=S+'🧬️schema/🧬️mutations/'; FX=S+'🧪️tests/🧫️fixtures/🧬️mutations/'; Q=S+'🚪️io/🪶️sqlite/📸️snapshot/'; J=lambda p:json.loads(rd(p))
MK='change-site-importance-class'; PM='ChangeSiteImportanceClass'; U='https://json.schemas.assets.semio-tech.com/s/norm-eurocode/en1998/'
L=[('change-stated-zero','0️⃣️change-stated-zero','ChangeStatedZero',385),('remove-stated-zero','🕳️remove-stated-zero','RemoveStatedZero',386)]
sn=lambda k:k.replace('-','_'); lc=lambda p:p[0].lower()+p[1:]
def en(t): return t.replace('Vdi3805','En1998').replace('vdi3805','en1998').replace('🏭️en1998','🫨️en1998')
def ren(t,k,d,p): return t.replace('✏️'+MK,d).replace(MK,k).replace(sn(MK),sn(k)).replace(PM,p).replace(lc(PM),lc(p))
EX=(('curves[id=curve-kvs].points','site.sApR'),('e.g. a data sheet or a test report','e.g. the seismic zone map or the zone entry of the municipality'),('z. B. ein Datenblatt oder ein Prüfbericht','z. B. die Karte der Erdbebenzonen oder die Zonenangabe der Gemeinde'))
def ex(t):
    for a,b in EX: t=t.replace(a,b)
    return t
# 1 leaves
for k,d,p,tag in L:
    for f in('🦀️.rs','🔺️diff/🦀️.rs','↩️inverse/🦀️.rs','🧬️schema/🟦️.ts'): wr(M+d+'/'+f,en(rd(V+'🧬️schema/🧬️mutations/'+d+'/'+f)))
    j=json.loads(en(rd(V+'🧬️schema/🧬️mutations/'+d+'/🔣️.json'))); j['binaryTag']=tag; wr(M+d+'/🔣️.json',json.dumps(j,ensure_ascii=False,indent=2)+'\n')
    j=json.loads(ex(rd(V+'🧬️schema/🧬️mutations/'+d+'/🧬️schema/🔣️.json'))); j['$id']=U+f'mutation/{k}/schema.json'; j['required'].insert(0,'mutation'); j['properties']={'mutation':{'const':lc(p)},**j['properties']}; wr(M+d+'/🧬️schema/🔣️.json',json.dumps(j,ensure_ascii=False,indent=2)+'\n')
# 2 group, dispatch, codecs
g=M+'🏢️buildings-site/🦀️.rs'
ed(g,(f'pub mod {sn(MK)};\n',f'pub mod {sn(MK)};\n'+''.join(f'#[path = "../{d}/🦀️.rs"]\npub mod {sn(k)};\n' for k,d,p,_ in L)),(f'    {PM}({sn(MK)}::{PM}),\n',f'    {PM}({sn(MK)}::{PM}),\n'+''.join(f'    {p}({sn(k)}::{p}),\n' for k,d,p,_ in L)),
   ('EN 1998 buildings mutation leaves: site.','EN 1998 buildings mutation leaves: site, and the statements about its zeros.'),('Dispatch for the buildings site mutation leaves.','Dispatch for the site mutation leaves and the statements about zeros.'))
ed(M+'🏢️buildings-site/📦️packages/🦀️rust/Cargo.toml',('semio-s-artifact-norm-en1998-model = { workspace = true }\n','semio-s-artifact-norm-en1998-model = { workspace = true }\nsemio-s-plugin-norm-compliance = { workspace = true }\n'),('"semio-s-artifact-norm-en1998-model/test-support"]','"semio-s-artifact-norm-en1998-model/test-support", "semio-s-plugin-norm-compliance/test-support"]'))
ed(M+'🏢️buildings/🦀️.rs',(sn(MK)+', change_site_s_ap_r}',sn(MK)+', change_site_s_ap_r, change_stated_zero, remove_stated_zero}'))
def after(p,need,skip=()):
    t=rd(p).split('\n'); out=[]; n=0
    for l in t:
        out.append(l)
        if any(re.search(r'(?<![A-Za-z0-9_-])'+q+r'(?![A-Za-z0-9_-])',l) for q in(MK,sn(MK),PM)) and not any(s in l for s in skip): out+=[ren(l,k,d,p_) for k,d,p_,_ in L]; n+=1
    assert n==need,(p,n); wr(p,'\n'.join(out))
after(S+'🧪️tests/🫨️mutate-en1998-1/🥒️.feature',2); after(S+'🚪️io/📝️text/🧬️mutations/🦀️.rs',2)
p=S+'🚪️io/📝️text/🧬️mutations/🏢️buildings/🦀️.rs'; t=rd(p); u=f'use semio_s_artifact_norm_en1998_mut_buildings::{sn(MK)}::{PM};\n'; t=sub(t,u,u+''.join(ren(u,k,d,p_) for k,d,p_,_ in L)); m=re.search(rf'/// 📖 Parses the arguments of `{MK}`\..*?\n}}\n',t,re.S); assert m
t=t.replace(m[0],m[0]+'''
/// ✍️ Prints `change-stated-zero` as an op-text line.
pub fn print_change_stated_zero(p: &ChangeStatedZero) -> String {
    format!("change-stated-zero path={} new-reason={}", enc_json(&p.path), enc_json(&p.new_reason))
}

/// 📖 Parses the arguments of `change-stated-zero`.
pub fn parse_change_stated_zero(args: &Args) -> Result<ChangeStatedZero, String> {
    let arg = |k: &str| required(args, "change-stated-zero", k);
    Ok(ChangeStatedZero { path: dec_json(&arg("path")?)?, new_reason: dec_json(&arg("new-reason")?)? })
}

/// ✍️ Prints `remove-stated-zero` as an op-text line.
pub fn print_remove_stated_zero(p: &RemoveStatedZero) -> String {
    format!("remove-stated-zero path={}", enc_json(&p.path))
}

/// 📖 Parses the arguments of `remove-stated-zero`.
pub fn parse_remove_stated_zero(args: &Args) -> Result<RemoveStatedZero, String> {
    let arg = |k: &str| required(args, "remove-stated-zero", k);
    Ok(RemoveStatedZero { path: dec_json(&arg("path")?)? })
}
'''); wr(p,t)
p=S+'🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio'; t=rd(p); nl=t.endswith('\n'); wr(p,t.rstrip('\n')+''.join(f'\nrecord {k} tag={tag}\nfield payload bytes' for k,_,_,tag in L)+('\n' if nl else ''))
p=S+'🧪️tests/🫨️mutate-en1998-1/🦀️.rs'; t=rd(p); l=f'    "{MK}",\n'; t=sub(t,l,l+''.join(ren(l,k,d,p_) for k,d,p_,_ in L)); m=re.search(rf'        "{MK}" => \(\n(?:.*\n){{4}}        \),\n',t); t=t.replace(m[0],m[0]+''.join(ren(m[0],k,d,p_) for k,d,p_,_ in L)); wr(p,t)
# 3 site edits withdraw a statement about the value they change
for k,p_ in(('change-site-s-ap-r','ChangeSiteSApR'),('change-site-a-gr','ChangeSiteAGr')):
    d=M+'✏️'+k; own=f'From<crate::{sn(k)}::{p_}>'
    ed(d+'/🦀️.rs',(f' + {own} {{\n    const',f' + {own} + From<crate::change_stated_zero::ChangeStatedZero> {{\n    const'),(f' + {own} {{\n    fn diff',f' + {own} + From<crate::change_stated_zero::ChangeStatedZero> {{\n    fn diff'))
    ed(d+'/🔺️diff/🦀️.rs',('En1998Diff { site: Some(site), ..Default::default() })','En1998Diff { site: Some(site), ..Default::default() }.following(base))'))
    f=d+'/↩️inverse/🦀️.rs'; t=rd(f); t=sub(t,f'where Op: {own} {{',f'where Op: {own} + From<crate::change_stated_zero::ChangeStatedZero> {{'); m=re.search(r'    Ok\(vec!\[(Op::from\(.*\))\]\)\n',t)
    t=t.replace(m[0],f'    let restored = std::iter::once({m[1]});\n    Ok(restored.chain(crate::change_stated_zero::restating(crate::{sn(k)}::diff::diff(payload, base).diff(), base)).collect())\n'); wr(f,t)
# 4 diff, model, root
p=S+'🧬️schema/🔺️diff/🦀️.rs'; t=rd(p); v=rd(V+'🧬️schema/🔺️diff/🦀️.rs')
f=re.search(r'    #\[state\(artifact\)\]\n    #\[cfg_attr\(.*\n    #\[value\(.*\n    pub stated_zeros: .*\n',v)[0]; imp=re.search(r'impl Vdi3805Diff \{\n    /// 🔗️ This edit together.*?\n\}\n',v,re.S)[0]
t=sub(t,'    pub tank_shell_assessments: En1998TankShellAssessmentDelta,\n','    pub tank_shell_assessments: En1998TankShellAssessmentDelta,\n'+f)
t=sub(t,'impl MutationDiff<En1998Snapshot> for En1998Diff {}\n',en(imp)+'\nimpl MutationDiff<En1998Snapshot> for En1998Diff {}\n')
t=sub(t,'        self.cases.absorb(other.cases);\n','''        self.cases.absorb(other.cases);
        if let Some(theirs) = other.stated_zeros {
            match self.stated_zeros.as_mut() {
                Some(ours) => ours.absorb(theirs),
                None => self.stated_zeros = Some(theirs),
            }
        }
''')
t=sub(t,'        *unpublished = next;\n','''        if let Some(rows) = &self.stated_zeros {
            next.stated_zeros = Some(rows.applied(base.stated())).filter(|rows| !rows.is_empty());
        }
        *unpublished = next;
''')
t=sub(t,'            && self.cases.is_empty()\n','            && self.cases.is_empty()\n            && self.stated_zeros.as_ref().is_none_or(|rows| rows.is_empty())\n')
l='            tank_shell_assessments: self.tank_shell_assessments.inverse(&base.tank_shell_assessments),\n'; t=sub(t,l,l+'            stated_zeros: self.stated_zeros.as_ref().map(|rows| rows.inverse(base.stated())),\n'); wr(p,t)
p=S+'🧬️schema/📸️snapshot/🦀️.rs'; t=rd(p); v=rd(V+'🧬️schema/📸️snapshot/🦀️.rs'); f=re.search(r'    #\[state\(artifact\)\]\n    #\[cfg_attr\(.*\n    #\[value\(.*\n    pub stated_zeros: .*\n',v)[0]
t=sub(t,'    pub tank_shell_assessments: Vec<En1998TankShellAssessment>,\n','    pub tank_shell_assessments: Vec<En1998TankShellAssessment>,\n'+f)
t=sub(t,'pub use semio_s_plugin_norm_compliance::design_case;\n','pub use semio_s_plugin_norm_compliance::design_case;\npub use semio_s_plugin_norm_compliance::StatedZero;\n')
t=sub(t,'/// 🌱 Initial subject of a live evaluation session: the worked example.\nimpl Default for En1998Snapshot {','#[path = "0️⃣️stated-zeros/🦀️.rs"]\nmod stated_zeros;\npub use stated_zeros::zero_paths;\n\n/// 🌱 Initial subject of a live evaluation session: the worked example.\nimpl Default for En1998Snapshot {')
t=sub(t,'            tank_shell_assessments: vec![],\n            cases: vec![],\n','            tank_shell_assessments: vec![],\n            cases: vec![],\n            stated_zeros: None,\n')
t=sub(t,'''    /// 🌍 Small very-low-seismicity document: the compliant office at a_gR = 0, where only the open row of the zone exemption remains (the showcase cannot reach it because it switches the other building checks off).
    pub fn low_seismicity() -> Self {
        let mut s = Self::compliant_de_office();
        s.site.s_ap_r = 0.0;
        s.site.a_gr = 0.0;
''','''    /// 🌍 Small very-low-seismicity document: the compliant office in zone 0, stated with its source, where only the rows of the zone exemption remain (the showcase cannot reach them because they switch the other building checks off).
    pub fn low_seismicity() -> Self {
        let mut s = Self::compliant_de_office();
        s.site.s_ap_r = 0.0;
        s.site.a_gr = 0.0;
        s.stated_zeros = Some(vec![StatedZero { path: "site.sApR".into(), reason: "Seismic zone map of DIN EN 1998-1/NA: the site lies in zone 0".into() }]);
''')
t=sub(t,'rust: include_str!("🦀️.rs"), typescript: semio_s_artifact_norm_en1998_model_typescript','rust: concat!(include_str!("🦀️.rs"), include_str!("0️⃣️stated-zeros/🦀️.rs")), typescript: semio_s_artifact_norm_en1998_model_typescript'); wr(p,t)
wr(S+'🧬️schema/📸️snapshot/0️⃣️stated-zeros/🦀️.rs','''//! 0️⃣ The site entries where 0 can be a true value, and the statements a document makes about them.

use super::En1998Snapshot;
use semio_framework_value::{DslValue, ToValue};
use semio_s_plugin_norm_compliance::{AnnexChoice, StatedZero, ZeroPath};

/// 🗺️ The plateau acceleration of the German annex, 0 in seismic zone 0.
const fn plateau(used: bool) -> ZeroPath {
    ZeroPath { template: "site.sApR", member: None, used, hint: ("the source that places the site in zone 0, such as the seismic zone map or the zone entry of the municipality", "die Quelle, nach der der Standort in Zone 0 liegt, etwa die Karte der Erdbebenzonen oder die Zonenangabe der Gemeinde") }
}

/// 🗺️ The reference ground acceleration of the other annexes, 0 where the national map gives none.
const fn ground(used: bool) -> ZeroPath {
    ZeroPath { template: "site.aGr", member: None, used, hint: ("the source that gives no seismic action for the site, such as the national seismic zone map", "die Quelle, nach der am Standort keine Erdbebeneinwirkung anzusetzen ist, etwa die nationale Karte der Erdbebenzonen") }
}

const DE_PATHS: &[ZeroPath] = &[plateau(true), ground(false)];
const EN_PATHS: &[ZeroPath] = &[plateau(false), ground(true)];

/// 🧭️ Where 0 can be true under `annex`; the acceleration the annex does not read is accepted but unused.
pub fn zero_paths(annex: AnnexChoice) -> &'static [ZeroPath] {
    if matches!(annex, AnnexChoice::De) { DE_PATHS } else { EN_PATHS }
}

impl En1998Snapshot {
    /// 0️⃣ The stated zeros of the document, sorted by path.
    pub fn stated(&self) -> &[StatedZero] {
        self.stated_zeros.as_deref().unwrap_or_default()
    }

    /// 🌳️ The entries [`zero_paths`] names, at their document paths.
    pub fn zero_entries(&self) -> DslValue {
        DslValue::Object(vec![("site".to_owned(), DslValue::Object(vec![("sApR".to_owned(), self.site.s_ap_r.to_value()), ("aGr".to_owned(), self.site.a_gr.to_value())]))])
    }

    /// 🚫️ Why this document cannot be imported: a list of stated zeros that is not in its one written form.
    pub fn import_refusal(&self) -> Option<semio_s_plugin_norm_compliance::LocalizedCopy> {
        semio_s_plugin_norm_compliance::statements_refusal(self.stated_zeros.as_deref())
    }
}
''')
p=S+'🧬️schema/🦀️.rs'; t=rd(p); l='    pub tank_shell_assessments: Vec<En1998TankShellAssessment>,\n'; t=sub(t,l,l+f); t=sub(t,'use semio_s_artifact_norm_en1998_model::{En1998Accelerogram,','use semio_s_artifact_norm_en1998_model::{StatedZero, En1998Accelerogram,')
for l,n in(('            tank_shell_assessments: self.tank_shell_assessments.clone(),\n','            stated_zeros: self.stated_zeros.clone(),\n'),('            tank_shell_assessments: snapshot.tank_shell_assessments,\n','            stated_zeros: snapshot.stated_zeros,\n')): t=sub(t,l,l+n)
wr(p,t)
c=lambda o:json.dumps(o,ensure_ascii=False,separators=(',',':'))
f_attrs=[l for l in f.split('\n') if 'skip_serializing_if' in l]; assert len(f_attrs)==2
for f in('🧬️schema/📸️snapshot/🔣️.json','🧬️schema/🔣️.json','🧬️schema/🔺️diff/🔣️.json'):
    v=J(V+f); t=rd(S+f)
    if 'diff' not in f: v['properties']['statedZeros']['x-semio-rust']={'attributes':[l.strip() for l in f_attrs]}
    key='StatedZerosRows' if 'diff' in f else 'StatedZero'; d=json.loads(ex(c(v['$defs'][key])).replace('s/norm/vdi3805','s/norm-eurocode/en1998'))
    m=re.search(r'^  "properties": ?\{.*\},?$',t,re.M); line=m[0]; i=len(line.rstrip(','))-1; assert line[i]=='}'; t=t[:m.start()]+line[:i]+',"statedZeros":'+c(v['properties']['statedZeros'])+line[i:]+t[m.end():]
    m=re.search(r'^  "\$defs": ?\{\n',t,re.M); t=t[:m.end()]+f'    "{key}":{c(d)},\n'+t[m.end():]; assert json.loads(t)['$defs'][key]; wr(S+f,t)
exec(rd(os.path.join(os.path.dirname(os.path.abspath(__file__)),'stated2.py')))
