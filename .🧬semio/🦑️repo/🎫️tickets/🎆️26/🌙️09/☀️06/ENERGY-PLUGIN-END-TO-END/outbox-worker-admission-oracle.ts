import {readFile} from "node:fs/promises";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./outbox-worker-admission.fixture.json";
const schema=JSON.parse(await readFile(new URL("./🗑️generated/outbox-generation/command-schema.json",import.meta.url),"utf8"));
const valid=new Ajv({strict:false}).compile(schema.$defs.Code);
if(!valid("local.outbox-not-ready")||!valid("local.read-only")||valid("local.fake"))throw Error("refusal schema mismatch");
using db=new Database(":memory:");
const select=db.query<{accepted:number;code:string|null},[number,string,string]>("SELECT CASE WHEN ?1=1 THEN 0 WHEN ?2!='none' AND ?3!='ready' THEN 0 ELSE 1 END AS accepted, CASE WHEN ?1=1 THEN 'local.read-only' WHEN ?2!='none' AND ?3!='ready' THEN 'local.outbox-not-ready' ELSE NULL END AS code");
for(const row of fixture.cases){const got=select.get(Number(row.readOnly),row.binding,row.writer)!;if(Boolean(got.accepted)!==row.accepted||got.code!==(row.code??null))throw Error(row.name);}
console.log(`Ajv validated the refusal enum; SQLite matched ${fixture.cases.length} independent admission expectations.`);
