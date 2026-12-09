import {readFile,writeFile,mkdir,access} from 'node:fs/promises';
import {dirname,relative,resolve} from 'node:path';
import {createHash} from 'node:crypto';
const root='/Users/ueli/Documents/semio', owner=resolve(root,'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any'), original=resolve(root,'🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/🧪️tests/🏗️ifc-round-trip/🦀️.rs'), target=resolve(owner,'🚪️io/🧪️tests/🏛️official/🦀️.rs'), manifest=resolve(owner,'📦️packages/🦀️rust/Cargo.toml'), fixtures=resolve(owner,'🧪️tests/🧫️fixtures/🏛️official');
const source=await readFile(original,'utf8'), toml=await readFile(manifest,'utf8');
const old='../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️official/', replacement=relative(dirname(target),fixtures).replaceAll('\\','/')+'/';
if(!source.includes(old)||!source.includes('the_ifc4_codec_refuses_an_ifc2x3_file')||!source.includes('the_official_ifc4_samples_import_and_export_with_the_contract_entity_counts')||!toml.includes('name = "semio-s-artifact-stdio-ifc-4"')||toml.includes('name = "ifc4_official_round_trip"'))throw Error('Source or manifest changed');
try{await access(target);throw Error('Target already exists')}catch(e){if(e.code!=='ENOENT')throw e}
const shared=source.replaceAll(old,replacement), fromAssembly=relative(dirname(original),target).replaceAll('\\','/'), fromManifest=relative(dirname(manifest),target).replaceAll('\\','/'), assembly='//! 🏗️ The Stdio BIM composition retains the shared IFC4 official exchange laws.\n#[path = "'+fromAssembly+'"]\nmod ifc4_official_round_trip;\n', next=toml+'\n[[test]]\nname = "ifc4_official_round_trip"\npath = "'+fromManifest+'"\n';
const contract=JSON.parse(await readFile(resolve(fixtures,'🔣️.json'),'utf8'));if(contract.samples.length!==3)throw Error('Expected three official samples');
for(const row of contract.samples){const bytes=await readFile(resolve(fixtures,row.file));const count=(bytes.toString().match(/(?:^|\n)\s*#\d+\s*=/g)||[]).length;if(bytes.length!==row.bytes||count!==row.entityCount||createHash('sha256').update(bytes).digest('hex')!==row.sha256||!shared.includes(row.file))throw Error('Fixture mismatch: '+row.file)}
if(resolve(dirname(original),fromAssembly)!==target||resolve(dirname(manifest),fromManifest)!==target||resolve(dirname(target),replacement)!==fixtures||target.length>256)throw Error('Target path invalid');
export async function apply(){await mkdir(dirname(target),{recursive:true});await writeFile(target,shared,{flag:'wx'});await writeFile(original,assembly);await writeFile(manifest,next);}
console.log('Verified three fixtures, shared source, refusal assertion, and both target paths; no live edits');
