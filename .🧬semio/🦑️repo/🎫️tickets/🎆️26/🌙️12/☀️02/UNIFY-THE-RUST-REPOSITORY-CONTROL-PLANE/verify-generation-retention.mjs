/** 🛡️ Validate the proposed corpus and current installation records with Ajv. */
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
const read=path=>JSON.parse(readFileSync(path,"utf8"));
const fixture=read(new URL("./generation-retention-cases.json",import.meta.url));
const schema=read(new URL("./generation-retention-cases.schema.json",import.meta.url));
const actual=read(new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️schema/🧬️generation.json",import.meta.url));
const ajv=new Ajv({strict:false,allowUnionTypes:true}), valid=ajv.compile(schema);
if(!valid(fixture))throw Error(JSON.stringify(valid.errors));
for(const [kind,name] of [["Activation","current"],["Dispatch","dispatch"],["Dispatch","nativeDispatch"],["Dispatch","pendingDispatch"]]){
 const check=ajv.compile({$schema:actual.$schema,$defs:actual.$defs,$ref:"#/$defs/"+kind});
 for(const row of fixture.cases){const value=row.snapshot.roots[name];if(value!==null&&!check(value))throw Error(row.name+" "+name+" "+JSON.stringify(check.errors));}
}
const py=spawnSync("python3",["-I",fileURLToPath(new URL("./generation-retention-oracle.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});
if(py.status!==0)throw Error(py.stderr);
const output=JSON.parse(py.stdout);if(JSON.stringify(output)!==JSON.stringify(fixture.cases.map(row=>row.expected)))throw Error("oracle mismatch");
console.log(JSON.stringify({cases:output.length,schema:"passed",existingRecords:"passed",oracle:"passed"}));
