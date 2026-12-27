/** 🧰️ Real Cargo install outputs may include a library alongside installed binaries. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {installScratchWitnessV1} from "../🟦️.ts";
import fixture from "./🔣️witness.json" with {type:"json"};

test("only installed binaries and exact regular libraries witness removable scratch",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const oracle=db.query(`WITH pkgs AS (SELECT replace(substr(key,1,instr(key,' ')-1),'-','_') name,value FROM json_each(?1)),
   bins AS (SELECT b.value name FROM pkgs p,json_each(p.value,'$.bins') b),
   files AS (SELECT json_extract(value,'$.name') name,json_extract(value,'$.kind') kind FROM json_each(?2)),
   deps AS (SELECT substr(name,1,length(name)-2) stem,kind FROM files WHERE name LIKE '%.d')
   SELECT (NOT EXISTS(SELECT 1 FROM pkgs p WHERE json_array_length(p.value,'$.bins')=0) AND EXISTS(SELECT 1 FROM deps d JOIN bins b ON b.name=d.stem WHERE d.kind='file') AND NOT EXISTS(
    SELECT 1 FROM deps d WHERE d.kind<>'file' OR NOT EXISTS(SELECT 1 FROM bins b WHERE b.name=d.stem) AND NOT EXISTS(
     SELECT 1 FROM pkgs p JOIN files f ON f.name='lib'||p.name||'.rlib' AND f.kind='file' WHERE d.stem='lib'||p.name))) AS valid`).get(JSON.stringify(row.installs),JSON.stringify(row.entries)) as {valid:number};
  expect(Boolean(oracle.valid),row.name).toBe(row.valid);
  if(row.valid)expect(installScratchWitnessV1(row.installs,row.entries).length,row.name).toBe(row.binaries);
  else expect(()=>installScratchWitnessV1(row.installs,row.entries),row.name).toThrow();
 }}finally{db.close();}
});
