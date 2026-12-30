import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { resolve, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
const base='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/';
const snapshot=base+'🧬️schema/📸️snapshot/', pkg=snapshot+'📦️packages/🦀️rust/', support=snapshot+'🛬️receive/📦️packages/🦀️rust/';
const path=base+'🚪️io/💾️binary/📸️snapshot/🪪️paged.rs';
const original=readFileSync(path,'utf8'),manifest=readFileSync(pkg+'Cargo.toml','utf8');
function replaceOnce(s,a,b){if(s.split(a).length!==2)throw Error('anchor changed: '+a);return s.replace(a,b)}
const [source,tests,...rest]=original.split('#[cfg(test)]\nmod tests {');if(rest.length||tests===undefined)throw Error('unique tests boundary required');
const oldImport='use crate::standards::v1_7::subsets::base::schema::{snapshot::*,stream_roles::{PdfGraphIdentity,PdfGraphPath,RoleCoverage}};';
const imports='use semio_s_artifact_stdio_pdf_model::standards::v1_7::subsets::base::schema::snapshot::model::{PdfIndirectObject,PdfDictEntry,PdfObject};\nuse semio_s_artifact_stdio_pdf_diff::standards::v1_7::subsets::base::schema::stream_roles::{PdfAdmittedStreamRole,PdfGraphIdentity,PdfGraphPath,RoleCoverage};';
let core=replaceOnce(source,oldImport,imports);core=replaceOnce(core,'use store::os_store::serialization::SnapshotValidation;',"use semio_os_kernel::os_store::serialization::SnapshotValidation;\npub struct PdfRoleInputs<'a>{pub objects:&'a [PdfIndirectObject],pub admitted_stream_roles:&'a [PdfAdmittedStreamRole]}");
core=core.replaceAll('PdfPagedRoleValidation','PdfRoleCore').replaceAll('PdfSnapshot',"PdfRoleInputs<'_>");
const reference='use crate::standards::v1_7::subsets::base::schema::stream_roles::{validate_role_inputs,PdfAdmittedStreamRole,PdfStreamRoleValue};';
const rewrittenReference="use semio_s_artifact_stdio_pdf_diff::standards::v1_7::subsets::base::schema::stream_roles::{validate_role_inputs,PdfStreamRoleValue};\n use semio_s_artifact_stdio_pdf_model::standards::v1_7::subsets::base::schema::snapshot::model::ObjRef;\n #[derive(Default)] struct TestSnapshot{objects:Vec<PdfIndirectObject>,admitted_stream_roles:Vec<PdfAdmittedStreamRole>}\n impl TestSnapshot{fn view(&self)->PdfRoleInputs<'_>{PdfRoleInputs{objects:&self.objects,admitted_stream_roles:&self.admitted_stream_roles}}}";
let candidateTests=replaceOnce(tests,reference,rewrittenReference).replaceAll('PdfPagedRoleValidation','PdfRoleCore').replaceAll('PdfSnapshot','TestSnapshot');
candidateTests=replaceOnce(candidateTests,'state.step(snapshot)?','state.step(&snapshot.view())?');
candidateTests=replaceOnce(candidateTests,'state.work_demand(&snapshot,4096)','state.work_demand(&snapshot.view(),4096)');
candidateTests=replaceOnce(candidateTests,'state.advance(&snapshot,effect)','state.advance(&snapshot.view(),effect)');
core+='#[cfg(test)]\nmod tests {'+candidateTests;
const adapter=`//! 🛂️ Delegates paid stream-role validation to the owned PDF role frontier.
use crate::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot;
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError};
use semio_os_kernel::os_store::serialization::SnapshotValidation;
use semio_s_artifact_stdio_pdf_receive::{PdfRoleCore,PdfRoleInputs};
fn input(s:&PdfSnapshot)->PdfRoleInputs<'_>{PdfRoleInputs{objects:&s.objects,admitted_stream_roles:&s.admitted_stream_roles}}
#[repr(transparent)]
#[derive(Default)]
pub struct PdfPagedRoleValidation(PdfRoleCore);
impl SnapshotValidation<PdfSnapshot> for PdfPagedRoleValidation{
 fn demands(&self,v:&PdfSnapshot,b:usize)->Result<RetirementDemand,ValueError>{SnapshotValidation::<PdfRoleInputs<'_>>::demands(&self.0,&input(v),b)}
 fn work_demand(&self,v:&PdfSnapshot,b:usize)->Result<u64,ValueError>{SnapshotValidation::<PdfRoleInputs<'_>>::work_demand(&self.0,&input(v),b)}
 fn advance(&mut self,v:&PdfSnapshot,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{SnapshotValidation::<PdfRoleInputs<'_>>::advance(&mut self.0,&input(v),e)}
 fn is_ready(&self)->bool{SnapshotValidation::<PdfRoleInputs<'_>>::is_ready(&self.0)}
 fn close_demands(&self,b:usize)->Result<RetirementDemand,ValueError>{SnapshotValidation::<PdfRoleInputs<'_>>::close_demands(&self.0,b)}
 fn close_step(&mut self,e:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{SnapshotValidation::<PdfRoleInputs<'_>>::close_step(&mut self.0,e)}
 fn terminal_is_empty(&self)->bool{SnapshotValidation::<PdfRoleInputs<'_>>::terminal_is_empty(&self.0)}
}
#[cfg(test)]
mod layout_tests{use super::*;#[test]fn paid_layout_is_identical(){assert_eq!(std::mem::size_of::<PdfPagedRoleValidation>(),std::mem::size_of::<PdfRoleCore>());assert_eq!(std::mem::align_of::<PdfPagedRoleValidation>(),std::mem::align_of::<PdfRoleCore>());}}
`;
const depNames=['semio-s-artifact-stdio-pdf-model','semio-s-artifact-stdio-pdf-diff','semio-framework-value','semio-os-kernel'];
const origLine=name=>{const a=manifest.split('\n').filter(l=>l.startsWith(name+' ='));if(!a.length)throw Error('dependency missing '+name);return a[0]};
const depLine=name=>origLine(name).replace(/path = "([^"]+)"/,(_,p)=>'path = "'+relative(resolve(support),resolve(pkg,p))+'"');
const draftManifest='[package]\nworkspace = "../../../../../../../../.."\nname = "semio-s-artifact-stdio-pdf-receive"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\n\n[package.metadata.semio]\nrole = "library"\n\n[lints]\nworkspace = true\n\n[lib]\npath = "../../🦀️.rs"\n\n[dependencies]\n'+depNames.map(depLine).join('\n')+'\n\n[dev-dependencies]\n'+depLine('semio-framework-test-original-snapshot-owners')+'\n';
const root='#[path = "🛂️role/🦀️.rs"] pub mod role;\npub use role::{PdfRoleCore,PdfRoleInputs};\n';
const ownerCargo=replaceOnce(manifest,origLine('semio-s-artifact-stdio-pdf-model'),origLine('semio-s-artifact-stdio-pdf-model')+'\nsemio-s-artifact-stdio-pdf-receive = { path = "../../🛬️receive/📦️packages/🦀️rust" }');
const workspacePath='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml',workspace=readFileSync(workspacePath,'utf8');const member='    "🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📦️packages/🦀️rust",';
const workspaceDraft=replaceOnce(workspace,member,member+'\n    "🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🛬️receive/📦️packages/🦀️rust",');
export const files=new Map([[path,adapter],[snapshot+'🛬️receive/🦀️.rs',root],[snapshot+'🛬️receive/🛂️role/🦀️.rs',core],[support+'Cargo.toml',draftManifest],[pkg+'Cargo.toml',ownerCargo],[workspacePath,workspaceDraft]]);
export const originalProduction=source;
export const proposedProduction=core.split('#[cfg(test)]\nmod tests {')[0];
export function reverseCore(s){return replaceOnce(replaceOnce(s.replaceAll("PdfRoleInputs<'_>",'PdfSnapshot').replaceAll('PdfRoleCore','PdfPagedRoleValidation'),imports,oldImport),"use semio_os_kernel::os_store::serialization::SnapshotValidation;\npub struct PdfRoleInputs<'a>{pub objects:&'a [PdfIndirectObject],pub admitted_stream_roles:&'a [PdfAdmittedStreamRole]}",'use store::os_store::serialization::SnapshotValidation;')}
if(process.argv[1]===fileURLToPath(import.meta.url)){if(process.argv[2]!=='--check')throw Error('checks-only: use --check');if(reverseCore(proposedProduction)!==originalProduction)throw Error('core body differs');console.log(JSON.stringify({version:1,mode:'in-memory-check-only',files:[...files].map(([path,data])=>({path,utf16:resolve(path).length,sha256:createHash('sha256').update(data).digest('hex')})),note:'No product files written. This candidate is not compiled; lockfile and carve metadata require owner work.'},null,2))}
