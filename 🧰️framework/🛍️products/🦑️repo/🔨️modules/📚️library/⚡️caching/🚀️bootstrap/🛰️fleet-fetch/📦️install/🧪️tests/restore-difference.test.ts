import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {fleetInstallRestoreDifferenceV1} from "../🟦️.ts";
import installSchema from "../../🧬️schema/🔣️.json" with {type:"json"};

test("restore mismatch vectors agree with SQLite and the diagnostic schema",()=>{
 const rows=JSON.parse(readFileSync(join(import.meta.dir,"restore-difference-vectors.json"),"utf8")),db=new Database(":memory:"),validate=new Ajv({strict:false}).compile({$ref:"#/definitions/InstallRestoreDifference",definitions:installSchema.definitions});
 for(const row of rows){const actual=fleetInstallRestoreDifferenceV1(row.expectedFingerprint,row.fingerprint,row.expected,row.shape,row.sameStore);expect(actual??null,row.id).toEqual(row.difference);if(actual)expect(validate(actual),row.id).toBe(true);const oracle=db.query("select case when ? != ? then 'fingerprint' when ? != ? then 'entries' when ? != ? then 'directories' when ? != ? then 'files' when ? != ? then 'links' when ? and ? != ? then 'sha256' end as field").get(row.expectedFingerprint,row.fingerprint,row.expected.entries,row.shape.entries,row.expected.directories,row.shape.directories,row.expected.files,row.shape.files,row.expected.links,row.shape.links,row.sameStore?1:0,row.expected.sha256,row.shape.sha256) as {field:string|null};expect(actual?.field??null,row.id).toBe(oracle.field);}
 db.close();
});

