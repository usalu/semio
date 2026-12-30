import {readFileSync,existsSync} from 'node:fs';
import {resolve,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import assert from 'node:assert/strict';
import Ajv from 'ajv';
import Parser from 'web-tree-sitter';
import {parsePatch,applyPatch} from 'diff';
const dir=dirname(fileURLToPath(import.meta.url));
const read=(name:string)=>readFileSync(resolve(dir,name),'utf8');
const fixture=JSON.parse(read('central-air-diagnostic.fixture.json'));
const validate=new Ajv({strict:true}).compile(JSON.parse(read('central-air-diagnostic.schema.json')));
assert(validate(fixture),JSON.stringify(validate.errors));
for(const change of [(d:any)=>delete d.cases[0].expected,(d:any)=>d.cases[1].loops.push(400),(d:any)=>d.cases[2].expected[0].kind='Unknown']){
 const doc=structuredClone(fixture);change(doc);assert.equal(validate(doc),false);
}
const hunks=parsePatch(read('central-air-diagnostic-draft.patch'));assert.equal(hunks.length,3);
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve('tree-sitter-wasms/out/tree-sitter-rust.wasm'))));
for(const h of hunks){
 const dest=h.newFileName!.replace(/^b\//,'');
 const old=h.oldFileName==='/dev/null'?'':readFileSync(h.oldFileName!.replace(/^a\//,''),'utf8');
 const cut=process.argv[2];
 if(cut){const path=resolve(cut,dest);if(h.oldFileName==='/dev/null')assert(!existsSync(path));else assert.equal(readFileSync(path,'utf8'),old,`capture drift: ${dest}`);}
 const result=applyPatch(old,h);assert.notEqual(result,false,dest);
 if(dest.endsWith('.rs'))assert.equal(parser.parse(result as string).rootNode.hasError(),false,dest);
 else assert.deepEqual(JSON.parse(result as string),fixture);
 if(dest.includes('🧬️encoder/🦀️.rs')){
  const added='    for design in &model.air_system_designs {\n        diagnostics.push(notice("epjson.air-system-design-unsupported", "AirSystemDesign", &id(design.id), "the central-air design cannot be represented in EnergyPlus export; save the complete model as native JSON", "die zentrale Lüftungsauslegung kann im EnergyPlus-Export nicht dargestellt werden; speichern Sie das vollständige Modell als natives JSON"));\n    }\n';
  assert.equal((result as string).replace(added,''),old,'existing encoder and notices preserved');
 }
}
const bridge=readFileSync(resolve('✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🌉️bridge/🦀️.rs'),'utf8');
assert(bridge.includes('if model.air_loops.is_empty() && model.air_system_designs.is_empty() { return Ok(()); }'));
assert(bridge.includes('ends_with("-unsupported")'));
console.log(`PASS Ajv fixture, ${hunks.length} exact patch targets, original encoder preservation and Rust grammar`);
