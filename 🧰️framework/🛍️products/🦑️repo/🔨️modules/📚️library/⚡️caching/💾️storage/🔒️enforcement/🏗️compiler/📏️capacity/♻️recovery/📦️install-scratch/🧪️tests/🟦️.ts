import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {planInstallScratchV1,requireInstallScratchStampV1} from "../🟦️.ts";

test("release scratch plan keeps all other paths and rejects ambiguous entries",()=>{
 const db=new Database(":memory:"),validate=new Ajv({strict:true}).compile(schema.definitions.Entry);
 try{for(const row of fixture.cases){
  for(const entry of row.entries)expect(validate(entry)).toBe(true);
  if(row.error){expect(()=>planInstallScratchV1(row.entries)).toThrow();continue;}
  const oracle=db.query("select json_extract(value,'$.name') name,json_extract(value,'$.bytes') bytes from json_each(?1) where json_extract(value,'$.name') in ('.fingerprint','build','deps','examples','incremental') order by json_extract(value,'$.name')").all(JSON.stringify(row.entries)) as {name:string;bytes:number}[];
  const actual=planInstallScratchV1(row.entries);
  expect(actual.names).toEqual(row.expected);expect(actual.bytes).toBe(row.bytes);expect(actual.names).toEqual(oracle.map(x=>x.name));expect(actual.bytes).toBe(oracle.reduce((n,x)=>n+x.bytes,0));
 }}finally{db.close();}
});

test("retirement requires the exact valid dry-plan stamp",()=>{
 const db=new Database(":memory:");try{for(const row of fixture.stampCases){
  const oracle=db.query("select length(?1)=64 and ?1 not glob '*[^0-9a-f]*' and ?1=?2 as accepted").get(row.expected,row.actual) as {accepted:number};
  expect(Boolean(oracle.accepted)).toBe(row.accepted);
  if(row.accepted)expect(()=>requireInstallScratchStampV1(row.actual,row.expected)).not.toThrow();else expect(()=>requireInstallScratchStampV1(row.actual,row.expected)).toThrow();
 }}finally{db.close();}
});
