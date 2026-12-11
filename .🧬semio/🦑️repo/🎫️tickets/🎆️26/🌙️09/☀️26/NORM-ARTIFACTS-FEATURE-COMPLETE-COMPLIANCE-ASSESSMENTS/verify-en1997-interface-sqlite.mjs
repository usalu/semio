import assert from "node:assert/strict";
import {readFileSync,mkdtempSync,writeFileSync,rmSync,mkdirSync} from "node:fs";
import {registerHooks} from "node:module";
import {join,resolve} from "node:path";
import {pathToFileURL,fileURLToPath} from "node:url";
import {DatabaseSync} from "node:sqlite";
const root=resolve("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any");
const framework=resolve("🧰️framework/📦️packages/🟦️typescript");
const exports=JSON.parse(readFileSync(join(framework,"package.json"),"utf8")).exports;
registerHooks({resolve(specifier,context,next){
 if(specifier==="bun:sqlite")return{url:"data:text/javascript,export { DatabaseSync as Database } from 'node:sqlite'",shortCircuit:true};
 if(specifier==="@semio-tech/norm-js/registry/contract")return{url:pathToFileURL(resolve("✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🟦️.ts")).href,shortCircuit:true};
 if(specifier.startsWith("@semio-tech/framework/")){const target=exports["."+specifier.slice("@semio-tech/framework".length)];if(typeof target==="string")return{url:pathToFileURL(join(framework,target)).href,shortCircuit:true}}
 return next(specifier,context);
},load(url,context,next){if(context.importAttributes?.type==="text")return{format:"module",source:"export default "+JSON.stringify(readFileSync(fileURLToPath(url),"utf8")),shortCircuit:true};return next(url,context)}});
const archive="🚪️io/🪶️sqlite/📸️snapshot";
const fixture=JSON.parse(readFileSync(join(root,archive,"🧪️tests/🧫️fixtures/🔣️.json"),"utf8")).snapshot;
function binary(v){const b=Buffer.alloc(8);b.writeDoubleBE(v);return {bits:b.readBigUInt64BE()}}
function convert(x){if(Array.isArray(x)){x.forEach(convert);return}if(x&&typeof x==="object")for(const [k,v] of Object.entries(x)){if(typeof v==="number"&&!['geotechnicalCategory','count','rows','columns'].includes(k))x[k]=binary(v);else convert(v)}}
convert(fixture);
const {en1997SnapshotToSqliteDatabase:project,en1997SnapshotFromSqliteDatabase:restore}=await import(pathToFileURL(join(root,archive,"🟦️.ts")).href);
const {exportSqliteDatabase,importSqliteDatabase}=await import("@semio-tech/framework/io/sqlite-snapshot");
const generated=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/NORM-ARTIFACTS-FEATURE-COMPLETE-COMPLIANCE-ASSESSMENTS/🗑️generated");mkdirSync(generated,{recursive:true});const work=mkdtempSync(join(generated,"en1997-interface-"));
try{for(const angle of [null,0,20]){
 const subject=structuredClone(fixture);if(angle!==null){subject.footings[0].baseInterfaceFrictionDeg=binary(angle);subject.footings[0].baseInterfaceReference="ground report 7"}
 const projected=await project(subject);assert.deepEqual(await restore(projected),subject);
 const file=join(work,"archive.sqlite");writeFileSync(file,await exportSqliteDatabase(projected));const db=new DatabaseSync(file);const q=db.prepare("SELECT base_interface_friction_deg value,base_interface_friction_deg_ieee754_bits bits,base_interface_reference reference FROM en1997_footing ORDER BY id LIMIT 1");q.setReadBigInts(true);const row=q.get();assert.equal(row.value,angle);assert.equal(row.bits,angle===null?null:BigInt.asIntN(64,binary(angle).bits));assert.equal(row.reference,angle===null?null:"ground report 7");db.close();assert.deepEqual(await restore(await importSqliteDatabase(readFileSync(file))),subject);
}}finally{rmSync(work,{recursive:true,force:true})}
console.log("EN1997 real TypeScript SQLite codec: absent, zero and 20° evidence roundtrip through Node SQLite");

for(const bits of [0x8000000000000000n,0x7ff8000000000123n]){const subject=structuredClone(fixture);subject.footings[0].baseInterfaceFrictionDeg={bits};subject.footings[0].baseInterfaceReference="ground report 7";assert.deepEqual(await restore(await importSqliteDatabase(await exportSqliteDatabase(await project(subject)))),subject)}
console.log("EN1997 interface angle preserves negative zero and NaN IEEE payloads");
