import {expect,test} from "bun:test";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import {pendingRetirementGeometryV1} from "../🟦️.ts";
import fixture from "./pending-geometry.json" with {type:"json"};

test("a pending retirement resumes under the envelope of its record, agreeing with SQLite",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-geometry-")),db=new Database(":memory:");
 try{for(const row of fixture){
  const directory=join(root,row.id);if(row.record!==null)writeFileSync(directory+".retire.json",JSON.stringify(row.record));
  if(row.expected==="refused"){expect(()=>pendingRetirementGeometryV1(directory),row.id).toThrow();continue;}
  const oracle=row.record===null?null:db.query("select json_extract(?1,'$.filesystemBytes') as filesystemBytes,json_extract(?1,'$.maximumPhysicalBytes') as maximumPhysicalBytes").get(JSON.stringify(row.record));
  expect(pendingRetirementGeometryV1(directory)??null,row.id).toEqual(row.expected);expect(oracle,row.id).toEqual(row.expected);
 }}finally{db.close();rmSync(root,{recursive:true,force:true});}
});
