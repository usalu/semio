import fs from 'node:fs';import path from 'node:path';import assert from 'node:assert/strict';import {Database} from 'bun:sqlite';import Ajv from 'ajv';import {landChangesetV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts';import {compileJsonSchemaSubset} from '../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts';
const t=import.meta.dirname,g=t+'/🗑️generated',root='/Users/ueli/.l/3f08/c/11ee309f406c/',bytes=fs.readFileSync(t+'/bim-dxf-mounted-cancel-layer-review.json');
assert.equal(Bun.SHA256.hash(bytes,'hex'),'41a29256e104e631e835c1a4558750c912dba3fe3d4dc62e9abf0675530bfc67');
const review=JSON.parse(bytes),schema=JSON.parse(fs.readFileSync(t+'/bim-source-layer-review.schema.json'));assert.ok(new Ajv().validate(schema,review));assert.deepEqual(compileJsonSchemaSubset(schema).validate(review),[]);
const dependencies=new Set(['Cargo.toml','Cargo.lock','config.toml','package.json','pnpm-lock.yaml','bun.lock','bun.lockb','package-lock.json','yarn.lock']);
function allowed(p){let parts=p.split('/');return !path.isAbsolute(p)&&!/[\\:\0]/u.test(p)&&parts.every(s=>s&&s!=='.'&&s!=='..')&&!parts.includes('.cargo')&&!dependencies.has(path.basename(p));}
for(const bad of ['/absolute','a/../b','a//b','a/./b','a\\b','a/.cargo/config.toml','a/Cargo.toml','a/Cargo.lock','a/package.json'])assert.equal(allowed(bad),false,bad);
let db=new Database(':memory:');db.run('create table parent(path text primary key, digest text)');db.run('create table selected(path text primary key, before text, after text, stage text)');
const put=db.query('insert or replace into parent values (?,?)');
for(const stage of [...fs.readdirSync(g+'/am').sort().map(n=>'am/'+n),'rff','ime','preview','export','compiler']){for(const row of landChangesetV1(g+'/'+stage).entries)put.run(row.path,row.after??null);}
for(const row of JSON.parse(fs.readFileSync(g+'/sheet-draft-1625.json')).changes)put.run(row.path,row.after);
const review1739=fs.readFileSync(t+'/bim-dxf-cargo-layer-review-1739.json');assert.equal(Bun.SHA256.hash(review1739,'hex'),'38d87b46035973542d38d176f89002d425bda2b65c4bc69f1dbeeca60bcde91c');
for(const row of JSON.parse(review1739).changes)put.run(row.path,row.after);
const add=db.query('insert into selected values (?,?,?,?)');
for(const row of review.changes){assert.ok(allowed(row.path));assert.ok(new TextEncoder().encode(row.path).length<=256);assert.notEqual(row.before,row.after);assert.equal(row.source,'object');
let data=fs.readFileSync(g+'/sheet-objects/'+row.after);assert.equal(Bun.SHA256.hash(data,'hex'),row.after);let parent=db.query('select digest from parent where path=?').get(row.path);if(!parent){let full=root+row.path;parent={digest:fs.existsSync(full)?Bun.SHA256.hash(fs.readFileSync(full),'hex'):null};}assert.equal(parent.digest,row.before,'preimage '+row.path);add.run(row.path,row.before,row.after,row.stage);}
const groups=db.query('select stage,count(*) as n from selected group by stage order by stage').all();assert.deepEqual(groups,[{stage:'guest',n:2},{stage:'host',n:1}]);assert.equal(db.query('select count(*) as n from selected').get().n,3);
console.log('Pinned neutral review passes production schema, independent AJV/SQLite selection and path checks; staged preimages match 1739 chain. Real sealed parent and closure remain unverified.');db.close();
