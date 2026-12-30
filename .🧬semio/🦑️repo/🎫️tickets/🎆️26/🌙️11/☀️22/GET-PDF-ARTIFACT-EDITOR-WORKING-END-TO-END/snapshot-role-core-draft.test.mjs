import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { DatabaseSync } from 'node:sqlite';
import { resolve } from 'node:path';
import { files, originalProduction, proposedProduction, reverseCore } from './snapshot-role-core-draft.mjs';
const require=createRequire(import.meta.url),Ajv=require('ajv');
const read=name=>JSON.parse(readFileSync(new URL(name,import.meta.url),'utf8'));
const cases=read('./snapshot-role-delegation.cases.json'),schema=read('./snapshot-role-delegation.schema.json');
test('schema and no semantic edits to copied-in-memory core',()=>{assert.equal(new Ajv({strict:false}).validate(schema,cases),true);assert.equal(reverseCore(proposedProduction),originalProduction);assert.ok([...files.keys()].every(p=>resolve(p).length<=256));});
test('adapter forwards all retained calls and preserves live size witness',()=>{const p=[...files.entries()].find(([k])=>k.endsWith('🪪️paged.rs'))[1];for(const name of ['demands','work_demand','advance','is_ready','close_demands','close_step','terminal_is_empty'])assert.equal(p.split("SnapshotValidation::<PdfRoleInputs<'_>>::"+name+'(').length-1,1,name);assert.ok(p.includes('#[repr(transparent)]'));assert.ok(p.includes('paid_layout_is_identical'));});
function project(row){const coverage=row.phase===5&&row.coveragePending;return {quote:coverage?'coverage':'fixed',step:(!row.funded||row.closing||row.phase===6)?'none':coverage?'coverage':'normal',close:row.scratch?'coverage':'metadata'};}
const db=new DatabaseSync(':memory:');const query=db.prepare("select case when ?1=5 and ?2=1 then 'coverage' else 'fixed' end as quote, case when ?3=0 or ?4=1 or ?1=6 then 'none' when ?1=5 and ?2=1 then 'coverage' else 'normal' end as step, case when ?5=1 then 'coverage' else 'metadata' end as close");
for(const c of cases)test(c.id,()=>{assert.deepEqual(project(c),c.expected);assert.deepEqual({...query.get(c.phase,+c.coveragePending,+c.funded,+c.closing,+c.scratch)},c.expected)});

test('candidate Rust parses using independent tree-sitter',async()=>{const Parser=require('web-tree-sitter');await Parser.init();const lang=await Parser.Language.load(require.resolve('tree-sitter-wasms/out/tree-sitter-rust.wasm'));const parser=new Parser();parser.setLanguage(lang);for(const [path,source] of files)if(path.endsWith('.rs')){const tree=parser.parse(source);assert.equal(tree.rootNode.hasError(),false,path);tree.delete();}parser.delete();});
