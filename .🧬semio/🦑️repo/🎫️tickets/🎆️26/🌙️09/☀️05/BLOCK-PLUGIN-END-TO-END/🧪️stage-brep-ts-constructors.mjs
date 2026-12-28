import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {createPatch} from "diff";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const changes=[];
for(const [dim,old] of [["🧊️3d","meshUrl:'',tags:"],["🖐️5d","meshUrl:null,tags:"]]){
 const path=`✏️s/🔌️plugins/🧱️block/🗿️artifacts/${dim}/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts`,before=readFileSync(path,"utf8");
 if(before.split(old).length!==2)throw Error(`constructor anchor changed: ${path}`);
 const n=dim==="🧊️3d"?3:5,owner=n===3?"ownerSqlite0":"artifactSqlite0",sample=n===3?"specimen('0000000000000000')":"specimen(0n)";
 const test=`\ntest('Block${n}d typed BRep source survives the actual SQLite codec',async()=>{\n const value=${sample};value.representations[0]!.source={schema:'s.stdio.semio@v1/brep',sourceId:'source-solid-example',unit:'mm',frame:'right-handed-z-up',packBase64:'AAECf4D/'};\n const db=Database.deserialize(await exportSqliteDatabase(await ${owner}.block${n}dSnapshotToSqliteDatabase(value)));try{\n  expect(db.query('SELECT source_schema,source_id,source_unit,source_frame,source_pack_base64 FROM block${n}_representation').get()).toEqual({source_schema:'s.stdio.semio@v1/brep',source_id:'source-solid-example',source_unit:'mm',source_frame:'right-handed-z-up',source_pack_base64:'AAECf4D/'});\n  expect(()=>db.query('UPDATE block${n}_representation SET source_id=NULL').run()).toThrow();\n  expect(await ${owner}.block${n}dSnapshotFromSqliteDatabase(await importSqliteDatabase(db.serialize()))).toEqual(value);\n }finally{db.close()}\n});\n`;
 changes.push(createPatch(path,before,before.replace(old,old.replace(",tags:",",source:null,tags:"))+test,"live","proposed"));
}
const out=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated/brep-ts-constructors.patch");mkdirSync(dirname(out),{recursive:true});writeFileSync(out,changes.join(""));console.log(`staged ${changes.length} TS fixture constructors in ${out}`);
