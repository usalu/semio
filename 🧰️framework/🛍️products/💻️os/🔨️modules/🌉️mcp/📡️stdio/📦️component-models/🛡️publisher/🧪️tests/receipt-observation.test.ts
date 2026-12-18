import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {catalogObservedReceiptCurrentV1,catalogOutputsDigestV1,writeCatalogReceiptV1} from "../../../../../🔌️plugin/📇️registry/🧾️catalog-receipt/🟦️.ts";
import fixture from "./receipt-observation.json" with {type:"json"};

test("the original receipt validates observed roster bytes rather than a later disk state",()=>{
 const root=process.cwd(),generated=join(root,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated");mkdirSync(generated,{recursive:true});const out=mkdtempSync(join(generated,"receipt-roster-")),db=new Database(":memory:");
 const view={kind:()=>null,entries:()=>[],readText:()=>"",readBytes:()=>new Uint8Array()};
 try{
  for(const row of fixture){const file=join(out,row.path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,row.text);}
  writeCatalogReceiptV1(root,out,[]);const receipt=readFileSync(join(out,"🧾️receipt.json"),"utf8"),observed=fixture.map(row=>({path:row.path,bytes:readFileSync(join(out,row.path))}));
  expect(JSON.parse(receipt).outputs).toBe(catalogOutputsDigestV1(out));
  writeFileSync(join(out,"z.json"),"later");
  const rows=[observed,observed.map(row=>row.path==="z.json"?{...row,bytes:Buffer.from("later")}:row),observed.slice(1)];
  for(const [index,outputs] of rows.entries()){const expected=!!db.query<{valid:number},[number]>("select ? = 0 valid").get(index)!.valid;expect(catalogObservedReceiptCurrentV1(root,receipt,outputs,view)).toBe(expected);}
 }finally{db.close();rmSync(out,{recursive:true,force:true});}
});
