/** 🧰️ Contract: bytes of the repository tooling that ran a recipe never have to equal the captured cut (a peer edit of the tool must not restart a preparation), while the recipe script and every product input and output still must.
 * @see ../🟦️.ts `assertCargoPreparationCutBytesV1` */
import {tmpdir} from "node:os";
import {test,expect} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import fixture from "./🧰️tooling.json" with {type:"json"};
import {cargoPreparationImplementationOwnedV1,cargoPreparationInputV1,cargoPreparationSourceRootV1} from "../../🟦️.ts";
import {assertCargoPreparationCutBytesV1} from "../🟦️.ts";

test("tool program bytes are exempt, product bytes are not",()=>{
 for(const item of fixture.cases){
  const box=mkdtempSync(join(tmpdir(),"tool-")),live=join(box,"l"),cut=join(box,"c");
  try{
   const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
   for(const root of [live,cut])put(root,"recipe","recipe");
   put(live,fixture.tool,item.toolLive);put(cut,fixture.tool,item.toolCut);put(live,fixture.product,item.dataLive);put(cut,fixture.product,item.dataCut);
   const file=(path:string)=>cargoPreparationInputV1(live,join(live,path),"file");
   const row={version:1,root:live,sourceRoot:cargoPreparationSourceRootV1(),script:join(live,"recipe"),command:["run"],sources:[file("recipe"),file(fixture.tool)],resolverInputs:[],inputs:[file(fixture.product)],outputs:[],resolutions:[]};
   if(item.throws)expect(()=>assertCargoPreparationCutBytesV1(live,cut,[row]),item.id).toThrow("Preparation bytes differ from captured cut");
   else expect(()=>assertCargoPreparationCutBytesV1(live,cut,[row]),item.id).not.toThrow();
  }finally{rmSync(box,{recursive:true,force:true});}
 }
});

test("the tooling roots are the repository tooling and nothing else",()=>{
 const root="/checkout";
 for(const row of fixture.owned)expect([row.path,cargoPreparationImplementationOwnedV1(root,join(root,row.path))]).toEqual([row.path,row.owned]);
});
