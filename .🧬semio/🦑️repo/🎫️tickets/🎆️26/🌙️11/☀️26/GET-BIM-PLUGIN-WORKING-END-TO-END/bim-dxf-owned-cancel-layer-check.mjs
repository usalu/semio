import fs from 'node:fs';import path from 'node:path';import assert from 'node:assert/strict';import {Database} from 'bun:sqlite';import Ajv from 'ajv';import Ajv2020 from 'ajv/dist/2020.js';import lodash from 'lodash';import Parser from 'web-tree-sitter';import {landChangesetV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts';import {compileJsonSchemaSubset} from '../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts';
const t=import.meta.dirname,g=t+'/🗑️generated',root='/Users/ueli/.l/3f08/c/11ee309f406c/',bytes=fs.readFileSync(t+'/bim-dxf-owned-cancel-layer-review.json');
assert.equal(Bun.SHA256.hash(bytes,'hex'),'7093603b9d09da202560531d17f313050a98a8bed2f4544650b151c3b55c6b8a');
const review=JSON.parse(bytes),schema=JSON.parse(fs.readFileSync(t+'/bim-source-layer-review.schema.json'));assert.ok(new Ajv().validate(schema,review));assert.deepEqual(compileJsonSchemaSubset(schema).validate(review),[]);
const dependencies=new Set(['Cargo.toml','Cargo.lock','config.toml','package.json','pnpm-lock.yaml','bun.lock','bun.lockb','package-lock.json','yarn.lock']);
function allowed(p){let parts=p.split('/');return !path.isAbsolute(p)&&!/[\\:\0]/u.test(p)&&parts.every(s=>s&&s!=='.'&&s!=='..')&&!parts.includes('.cargo')&&!dependencies.has(path.basename(p));}
for(const bad of ['/absolute','a/../b','a//b','a/./b','a\\b','a/.cargo/config.toml','a/Cargo.toml','a/Cargo.lock','a/package.json'])assert.equal(allowed(bad),false,bad);
let db=new Database(':memory:');db.run('create table parent(path text primary key, digest text)');db.run('create table selected(path text primary key, before text, after text, stage text)');const put=db.query('insert or replace into parent values (?,?)');
for(const stage of [...fs.readdirSync(g+'/am').sort().map(n=>'am/'+n),'rff','ime','preview','export','compiler'])for(const row of landChangesetV1(g+'/'+stage).entries)put.run(row.path,row.after??null);
for(const row of JSON.parse(fs.readFileSync(g+'/sheet-draft-1625.json')).changes)put.run(row.path,row.after);
for(const name of ['bim-dxf-cargo-layer-review-1739.json','bim-dxf-mounted-cancel-layer-review.json','bim-dxf-history-limit-layer-review.json','bim-tooling-projection-layer-review.json'])for(const row of JSON.parse(fs.readFileSync(t+'/'+name)).changes)put.run(row.path,row.after);
const add=db.query('insert into selected values (?,?,?,?)');
for(const row of review.changes){assert.ok(allowed(row.path));assert.ok(new TextEncoder().encode(row.path).length<=256);assert.notEqual(row.before,row.after);assert.equal(row.source,'object');const data=fs.readFileSync(g+'/sheet-objects/'+row.after);assert.equal(Bun.SHA256.hash(data,'hex'),row.after);let parent=db.query('select digest from parent where path=?').get(row.path);if(!parent){let full=root+row.path;parent={digest:fs.existsSync(full)?Bun.SHA256.hash(fs.readFileSync(full),'hex'):null};}assert.equal(parent.digest,row.before,'preimage '+row.path);add.run(row.path,row.before,row.after,row.stage);}
assert.deepEqual(db.query('select stage,count(*) as n from selected group by stage order by stage').all(),[{stage:'guest',n:3},{stage:'host',n:1}]);assert.equal(db.query('select count(*) as n from selected').get().n,4);
const sources=review.changes.map(r=>fs.readFileSync(g+'/sheet-objects/'+r.after,'utf8'));await Parser.init({locateFile:()=>path.join(process.cwd(),'node_modules/web-tree-sitter/tree-sitter.wasm')});const parser=new Parser();parser.setLanguage(await Parser.Language.load(path.join(process.cwd(),'node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm')));
for(const [i,s] of sources.entries()){let tree=parser.parse(s);assert.equal(tree.rootNode.hasError(),false,review.changes[i].path);tree.delete()}
assert.ok(sources[0].includes('pub fn testkit_dxf_chunk_loading(&self) -> bool { self.loading.is_some() }'));
assert.ok(sources[1].includes('is_some_and(SheetVectors::testkit_dxf_chunk_loading)'));
for(const token of ['cancelled_at_state(snapshot, command, make, |_, stages| reached(stages)).await','reached(&work, &stages)','caller.cancel().cancel().await','work.begin_close()','caller.retirement_turn(CLOSE_GRANT','assert!(work.terminal_is_empty()'])assert.ok(sources[2].includes(token),token);
for(const token of ['async fn mounted_dxf_cancel_while_decoded_chunk_is_owned','work.testkit_dxf_chunk_loading()','cancelled_at_state','🧫️dxf-cancel.json'])assert.ok(sources[3].includes(token),token);
const previous=JSON.parse(fs.readFileSync(t+'/bim-dxf-mounted-cancel-layer-review.json')).changes;
const fixture=JSON.parse(fs.readFileSync(g+'/sheet-objects/'+previous[1].after)),fixtureSchema=JSON.parse(fs.readFileSync(g+'/sheet-objects/'+previous[2].after));assert.ok(new Ajv2020().validate(fixtureSchema,fixture));
const observations=[{stage:fixture.stage,owned:false},{stage:fixture.stage,owned:true},{stage:fixture.stage,owned:true}];assert.equal(lodash.findIndex(observations,x=>x.owned&&x.stage===fixture.stage),1);
const featurePins=[
 ['404f79ff449949b6eab56945645117a92643f367791f3d905106d722f158ced2','semio-s-artifact-bim-model-bim','features = ["testkit"]'],
 ['aa146a518a25e1528cde30813ff2e0f0fabb51571ab51555168bd19d1a0518b2','semio-s-artifact-bim-model-export-commands/testkit','semio-s-artifact-bim-model-sheets/testkit'],
 ['299d4b11ed8209a81e1bcc3c77dbc6bade9d3618153c45dead5052dfd4e2a468','semio-s-artifact-bim-model-sheets/testkit','name = "semio-s-artifact-bim-model-export-commands"'],
 ['d9c68c38cf64269058ee12722d12a10b632b23c3a09d0c0d012f4490ae258ced','testkit = [','semio-s-artifact-bim-model-svg/testkit']
];
for(const [hash,...needles] of featurePins){const raw=fs.readFileSync(g+'/am/01/objects/'+hash);assert.equal(Bun.SHA256.hash(raw,'hex'),hash);const text=raw.toString('utf8');for(const needle of needles)assert.ok(text.includes(needle),hash+' '+needle)}

const family=fs.readFileSync(g+'/am/01/objects/'+featurePins[0][0],'utf8').split('\n');assert.ok(family.some(line=>line.startsWith('semio-s-artifact-bim-model-bim =')&&line.includes('features = ["testkit"]')));
const bim=fs.readFileSync(g+'/am/01/objects/'+featurePins[1][0],'utf8').split('\n');assert.ok(bim.some(line=>line.startsWith('testkit =')&&line.includes('semio-s-artifact-bim-model-export-commands/testkit')));
const exportCommands=fs.readFileSync(g+'/am/01/objects/'+featurePins[2][0],'utf8').split('\n');assert.ok(exportCommands.some(line=>line.startsWith('testkit =')&&line.includes('semio-s-artifact-bim-model-sheets/testkit')));
console.log('Pinned source layer, AJV/SQLite selection, protected paths, exact staged preimages, Rust syntax, fixture predicate, receipt-harness route and testkit feature chain verified structurally; native runtime unrun.');db.close();
