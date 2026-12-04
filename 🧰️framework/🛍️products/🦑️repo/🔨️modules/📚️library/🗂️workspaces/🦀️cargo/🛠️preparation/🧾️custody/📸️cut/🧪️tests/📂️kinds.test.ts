import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import fixture from "./📂️kinds.json" with {type:"json"};
import {cargoPreparationInputV1,cargoPreparationSourceRootV1} from "../../🟦️.ts";
import {assertCargoPreparationCutBytesV1} from "../🟦️.ts";

test("captured inputs replay exact admitted observations",()=>{
 const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated");mkdirSync(base,{recursive:true});
 const db=new Database(":memory:");db.run("create table entries (side text, name text)");
 for(const item of fixture.cases){const box=mkdtempSync(join(base,"kind-")),live=join(box,"l"),cut=join(box,"c");try{
  mkdirSync(live);mkdirSync(cut);for(const root of [live,cut])writeFileSync(join(root,"recipe"),"recipe");
  for(const [root,names] of [[live,item.live],[cut,item.cut]] as const){if(item.kind!=="presence"||names.length)mkdirSync(join(root,"artifacts"));for(const name of names)writeFileSync(join(root,"artifacts",name),"x");}
  db.run("delete from entries");for(const [side,names] of [["l",item.live],["c",item.cut]] as const)for(const name of names)db.run("insert into entries values (?,?)",[side,name]);
  const suffix="suffix" in item?item.suffix:undefined;
  const query=item.kind==="presence"?"select count(*) as n from entries where side=?":item.kind==="directory"?"select group_concat(name, '|') as n from (select name from entries where side=? order by name)":"select group_concat(name, '|') as n from (select name from entries where side=? and substr(name, -length(?))=? order by name)";
  const values=(side:string)=>db.query(query).get(...(suffix?[side,suffix,suffix]:[side])) as {n:string|number|null};
  expect(values("l").n===values("c").n).toBe(item.same);
  const script=join(live,"recipe"),input=cargoPreparationInputV1(live,join(live,"artifacts"),item.kind as "directory"|"presence"|"discovery",suffix),row={version:1,root:live,sourceRoot:cargoPreparationSourceRootV1(),script,command:["run"],sources:[cargoPreparationInputV1(live,script,"file")],resolverInputs:[],inputs:[input],outputs:[],resolutions:[]};
  if(item.same)expect(()=>assertCargoPreparationCutBytesV1(live,cut,[row])).not.toThrow();else expect(()=>assertCargoPreparationCutBytesV1(live,cut,[row])).toThrow("Preparation bytes differ from captured cut");
 }finally{rmSync(box,{recursive:true,force:true});}}
 db.close();
});

test("drift and physical path refusals retain bounded input context",()=>{
 const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated");mkdirSync(base,{recursive:true});
 const box=mkdtempSync(join(base,"kind-")),live=join(box,"l"),cut=join(box,"c");try{
  mkdirSync(live);mkdirSync(cut);for(const root of [live,cut]){writeFileSync(join(root,"recipe"),"recipe");writeFileSync(join(root,"data"),root===live?"one":"two");}
  const script=join(live,"recipe"),input=cargoPreparationInputV1(live,join(live,"data"),"file"),row={version:1,root:live,sourceRoot:cargoPreparationSourceRootV1(),script,command:["run"],sources:[cargoPreparationInputV1(live,script,"file")],resolverInputs:[],inputs:[input],outputs:[],resolutions:[]};
  let failure:unknown;try{assertCargoPreparationCutBytesV1(live,cut,[row]);}catch(error){failure=error;}
  expect(String(failure)).toContain('"kind":"file"');expect(String(failure)).toContain('"path":"data"');expect(String(failure)).toContain('"recipe":"recipe"');expect(String(failure)).toContain('"expected":"sha256:');
  rmSync(join(cut,"data"));symlinkSync(join(live,"data"),join(cut,"data"));expect(()=>assertCargoPreparationCutBytesV1(live,cut,[row])).toThrow("Preparation cut input refused");
  const outside={...row,inputs:[{...input,path:join(box,"outside")}]};expect(()=>assertCargoPreparationCutBytesV1(live,cut,[outside])).toThrow();
  const invalid={...row,sources:[{...row.sources[0],kind:"presence"}]};expect(()=>assertCargoPreparationCutBytesV1(live,cut,[invalid])).toThrow("source/output");
 }finally{rmSync(box,{recursive:true,force:true});}
});
