import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {landBindDependenciesV1,landRelinkDependenciesV1} from "../🟦️.ts";
import fixture from "./binding.json" with {type:"json"};
import schema from "./binding-schema.json" with {type:"json"};

const limits={overlay:{mirrors:{}}} as Parameters<typeof landBindDependenciesV1>[2];

function runBindingCase(directory:string, row:(typeof fixture.cases)[number]):string{
 const live=join(directory,"live"),overlay=join(directory,"overlay");
 const source=join(directory,"generation"),destination=join(directory,"copy");
 const sibling=join(directory,"generation-next"),outside=join(directory,"outside");
 const modules=join(source,"node_modules"),slot=join("nested","app");
 const original=row.target==="workspace"?join(live,"pkg"):row.target==="prefix"?join(sibling,"pkg"):join(source,"pkg");
 for(const folder of [modules,destination,original,join(live,slot),join(overlay,slot),join(overlay,"pkg"),outside])mkdirSync(folder,{recursive:true});
 if(row.target==="escape")symlinkSync(outside,join(destination,"pkg"),"junction");
 else if(row.target!=="missing")mkdirSync(join(destination,"pkg"));
 const mapping=new Map([[source,destination]]);
 let endpoint:string;
 try{
  if(row.kind==="bind"){
   symlinkSync(modules,join(live,"node_modules"),"junction");
   symlinkSync(original,join(modules,"subject"),"junction");
   endpoint=join(overlay,"node_modules","subject");
   landBindDependenciesV1(live,overlay,limits,"",undefined,undefined,mapping);
  }else{
   writeFileSync(join(overlay,slot,"package.json"),"{}");
   symlinkSync(original,join(live,slot,"node_modules"),"junction");
   endpoint=join(overlay,slot,"node_modules");
   symlinkSync(original,endpoint,"junction");
   landRelinkDependenciesV1(live,overlay,undefined,[slot],undefined,mapping);
  }
  if(!existsSync(endpoint))return "missing";
  const resolved=realpathSync(endpoint);
  if(resolved===join(destination,"pkg"))return "copied";
  if(resolved===join(overlay,"pkg"))return "overlay";
  return resolved===original?"live":"outside";
 }catch{return "refused";}
}

test("scoped dependency relocations bind real packages and refuse a missing or escaping destination",()=>{
 const scratch=realpathSync(mkdtempSync(join(tmpdir(),"semio-bind-"))), database=new Database(":memory:");
 try{
  const oracle=database.query(`SELECT CASE
   WHEN $target IN ('missing','escape') THEN 'refused'
   WHEN $target = 'workspace' THEN 'overlay'
   WHEN $target = 'prefix' THEN 'live'
   ELSE 'copied' END AS result`);
  expect(fixture.version).toBe(schema.properties.version.const);
  for(const [index,row] of fixture.cases.entries()){
   expect(oracle.get({$target:row.target})).toEqual({result:row.expected});
   expect(runBindingCase(join(scratch,String(index)),row),JSON.stringify(row)).toBe(row.expected);
  }
 }finally{database.close();rmSync(scratch,{recursive:true,force:true});}
});
