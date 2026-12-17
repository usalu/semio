import assert from 'node:assert/strict';import {readFile,readdir} from 'node:fs/promises';import {resolve,relative,dirname} from 'node:path';
const processRoot='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d',host=processRoot+'/🔨️modules/🏠️host/🧰️owned',hub='🌎️hub/🧩️compositions/🏭️process/🗃️apps',edits=[],packages=new Set(),once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
async function walk(dir){const out=[];for(const e of await readdir(dir,{withFileTypes:true})){const p=dir+'/'+e.name;if(e.isDirectory())out.push(...await walk(p));else if(/\.(?:rs|toml)$/.test(e.name))out.push(p)}return out}
async function edit(p,fn){const b=await readFile(p,'utf8'),a=fn(b);assert.notEqual(a,b,p);edits.push([p,b,a])}
const source=host+'/👥️members/🦀️.rs';assert(Buffer.byteLength(resolve(source))<=256);try{await readFile(source);throw Error('member owner already exists')}catch(e){if(e.code!=='ENOENT')throw e}
const newSource=`//! 👥️ Process3D's exact B-Rep and Flow composed member group.
semio_os_kernel::space_member_groups! {
    pub enum Process3dMembers, Process3dMembersOpen {
        Brep(semio_s_artifact_stdio_semio_brep_member::SemioBrepMember),
        Flow(semio_s_artifact_stdio_semio_flow_member::SemioFlowMember),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use semio_os_kernel::os_store::MemberFactory;
    #[test]
    fn process3d_members_follow_the_composed_schema() {
        let actual: Vec<_> = Process3dMembers::OPEN_DECLARATIONS.iter().map(|d| (d.kind,d.standard,d.subset,d.schema)).collect();
        assert_eq!(actual, vec![("s.stdio.semio","v1","brep","stdio.semio"),("s.stdio.semio","v1","flow","stdio.semio")]);
        let slots = <semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot as semio_framework_schema_composition::ArtifactCompositionFields>::child_slots();
        assert_eq!(slots.iter().map(|slot| (slot.name,slot.many)).collect::<Vec<_>>(),vec![("stockSolid",false),("steps",false),("toolSolids",true)]);
        assert!(slots.iter().all(|slot| matches!(slot.selection, semio_framework_schema_composition::ChildSlotSelection::ArtifactKind("s.stdio.semio"))));
    }
}
`;edits.push([source,null,newSource]);
await edit(host+'/🦀️.rs',s=>once(s,'#[path = "🔓️snapshot-decode/🦀️.rs"]','#[path = "👥️members/🦀️.rs"]\nmod members;\npub use members::{Process3dMembers, Process3dMembersOpen};\n\n#[path = "🔓️snapshot-decode/🦀️.rs"]'));
const hostCargo=host+'/📦️packages/🦀️rust/Cargo.toml',memberBase='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/';await edit(hostCargo,s=>{let b=relative(dirname(resolve(hostCargo)),resolve(memberBase+'🧊️brep/👥️member/📦️packages/🦀️rust')),f=relative(dirname(resolve(hostCargo)),resolve(memberBase+'🌊️flow/👥️member/📦️packages/🦀️rust')),c=relative(dirname(resolve(hostCargo)),resolve('🧰️framework/🔨️modules/🧬️schema/🧩️composition/📦️packages/🦀️rust'));return once(s,'semio-os-kernel = { workspace = true }','semio-os-kernel = { workspace = true }\nsemio-framework-schema-composition = { path = "'+c+'" }\nsemio-s-artifact-stdio-semio-brep-member = { path = "'+b+'" }\nsemio-s-artifact-stdio-semio-flow-member = { path = "'+f+'" }')});
const files=[...await walk(processRoot),...await walk(hub+'/✏️process-editor'),...await walk(hub+'/👁️process-viewer')];for(const p of files){let b=await readFile(p,'utf8');if(p.endsWith('.rs')&&b.includes('semio_s_artifact_stdio_semio::SemioMembers')){let a=b.replaceAll('use semio_s_artifact_stdio_semio::SemioMembers;','use semio_s_artifact_process_process3d_host::Process3dMembers as SemioMembers;').replaceAll('semio_s_artifact_stdio_semio::SemioMembers','semio_s_artifact_process_process3d_host::Process3dMembers');edits.push([p,b,a]);}if(p.endsWith('Cargo.toml')&&b.includes('semio-s-artifact-stdio-semio = { workspace = true }')){let name=Bun.TOML.parse(b).package.name;packages.add(name);let a=b.replaceAll('semio-s-artifact-stdio-semio = { workspace = true }\n','');if(name==='semio-hub-process-editor-app'||name==='semio-hub-process-viewer-app'){let hp=relative(dirname(resolve(p)),resolve(host+'/📦️packages/🦀️rust'));a=once(a,'semio-os-kernel = { workspace = true }','semio-os-kernel = { workspace = true }\nsemio-s-artifact-process-process3d-host = { path = "'+hp+'" }');}if(name==='semio-s-artifact-process-process3d-model')a=once(a,'[dev-dependencies]','[dev-dependencies]\nsemio-s-artifact-process-process3d-host = { workspace = true }');edits.push([p,b,a])}}
for(const p of [processRoot+'/Cargo.lock','🌎️hub/Cargo.lock'])await edit(p,s=>{let blocks=s.split('\n\n');blocks=blocks.map(block=>{let m=block.match(/^name = "([^"]+)"/m);if(!m)return block;let n=m[1];if(n==='semio-s-artifact-process-process3d-host'){assert(block.includes(' "semio-s-artifact-process-process3d-mutations",'));return once(block,' "semio-s-artifact-process-process3d-mutations",',' "semio-s-artifact-process-process3d-mutations",\n "semio-s-artifact-stdio-semio-brep-member",\n "semio-s-artifact-stdio-semio-flow-member",\n "semio-framework-schema-composition",')}if(packages.has(n)){if(!block.includes(' "semio-s-artifact-stdio-semio",'))return block;let next=block.replace(' "semio-s-artifact-stdio-semio",\n','');if(n==='semio-hub-process-editor-app'||n==='semio-hub-process-viewer-app'||n==='semio-s-artifact-process-process3d-model')next=once(next,' "semio-os-kernel",',' "semio-os-kernel",\n "semio-s-artifact-process-process3d-host",');return next}return block});return blocks.join('\n\n')});
for(const[p,,a]of edits){assert(Buffer.byteLength(resolve(p))<=256,p);if(p.endsWith('.rs')){const r=Bun.spawnSync(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt','--edition','2024','--config','skip_children=true','--emit','stdout'],{stdin:Buffer.from(a),stdout:'ignore',stderr:'pipe'});assert.equal(r.exitCode,0,p+' '+r.stderr.toString())}else if(p.endsWith('Cargo.toml'))Bun.TOML.parse(a)}
export const plannedEdits=edits;console.log('Process3D narrow members staged across '+edits.length+' files; two exact subset declarations.');
