import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {releaseKilledTestImagesV1,stageImagesHeldV1} from "../🟦️.ts";
import {STAGE_POOL_POLICY_V1,stagePoolTakeV1} from "../../🎰️pool/🟦️.ts";
import {STAGE_RUN_PROTOCOL_V1,withStageOverlayV1} from "../../🟦️.ts";

const put=(path:string,text:string):void=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
const scratch=(body:(folder:string)=>void|Promise<void>)=>async()=>{const folder=realpathSync(mkdtempSync(join(tmpdir(),"images-")));try{await body(folder);}finally{rmSync(folder,{recursive:true,force:true});}};
/** 🧫️ A mount table of invented images: detaching removes the row unless its mount is named busy. */
const table=(rows:{image:string;target:string}[],busy:readonly string[]=[])=>{const asked:string[]=[];return {asked,ports:{may:()=>true,list:()=>rows.map(row=>({...row,device:"/dev/disk99"})),detach:(mount:string,image:string)=>{asked.push(mount);if(busy.includes(mount))return false;rows.splice(rows.findIndex(row=>row.target===mount),1);return true;}}};};

test("only an image whose file and mount lie below the sandbox of the same overlay is detached, and what stays is named",scratch(folder=>{
 const overlay=join(folder,"pool-0"),sandbox=join(overlay,".cache/test-sandbox/r1/.cache/b");mkdirSync(sandbox,{recursive:true});
 const own={image:join(sandbox,"l/fixed.dmg"),target:join(sandbox,"l/m")},busy={image:join(sandbox,"o/fixed.dmg"),target:join(sandbox,"o/m")};
 const live={image:join(folder,"live/.cache/b/g/fixed.dmg"),target:join(folder,"live/.cache/b/g/m")},foreign={image:join(folder,"x/p/fixed.dmg"),target:join(sandbox,"p/m")},renamed={image:join(folder,"pool-9/.cache/test-sandbox/r/fixed.dmg"),target:join(overlay,".cache/test-sandbox/r/m")},prefix={image:join(folder,"pool-0x/.cache/test-sandbox/r/fixed.dmg"),target:join(folder,"pool-0x/.cache/test-sandbox/r/m")};
 const state=table([own,busy,live,foreign,renamed,prefix],[busy.target]);
 expect([...stageImagesHeldV1(overlay,state.ports)].sort()).toEqual([busy.target,foreign.target,renamed.target].sort());
 expect(state.asked).toEqual([own.target,busy.target]);
}));

test("an overlay whose image cannot be detached is neither taken nor renamed, and the next number is taken instead",scratch(async folder=>{
 const count=2,busy=new Set([join(folder,STAGE_POOL_POLICY_V1.prefix+"0"),join(folder,STAGE_POOL_POLICY_V1.prefix+"1")]);
 for(const overlay of busy)put(join(overlay,"kept"),"");
 const taken=await stagePoolTakeV1({base:folder,stage:"s",holder:"h",count,policy:STAGE_POOL_POLICY_V1,lock:()=>()=>{},busy:()=>false,finished:()=>false,realSuffix:".real",report:()=>{},cancelled:()=>Error("cancelled"),now:()=>1,blocked:overlay=>busy.has(overlay)});
 expect(taken.overlay).toBe(join(folder,STAGE_POOL_POLICY_V1.prefix+"2"));
 for(const overlay of busy)expect(Bun.file(join(overlay,"kept")).size).toBe(0);
 taken.release();
}));

test("an images port given to a stage run reaches the pool: an overlay it holds is passed over",scratch(async folder=>{
 const live=join(folder,"live"),stage=join(folder,"stage"),base=join(folder,"base"),held=join(base,STAGE_POOL_POLICY_V1.prefix+"0"),target=join(held,".cache/test-sandbox/r/m"),built:string[]=[];
 mkdirSync(join(held,".cache/test-sandbox"),{recursive:true});mkdirSync(live);put(join(stage,"tree/new.txt"),"staged\n");
 put(join(stage,"stage.json"),JSON.stringify({version:1,id:"stage",lane:"T1",title:"t",bases:{"new.txt":null},deletes:[]}));
 const state=table([{image:join(folder,"foreign/fixed.dmg"),target}]);
 await expect(withStageOverlayV1({root:live,directory:stage,files:[],language:"en",environment:{}},{rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:base,pool:{...STAGE_POOL_POLICY_V1,count:2,images:state.ports},build:async(_root,overlay)=>{built.push(overlay);throw Error("built");}},async()=>{})).rejects.toThrow("built");
 expect(built).toEqual([join(base,STAGE_POOL_POLICY_V1.prefix+"1")]);
}));

test("after a kill only the images of sandboxes whose owner is gone are detached",scratch(folder=>{
 const parent=join(folder,".cache/test-sandbox"),row=(unit:string)=>({image:join(parent,unit,".cache/b/l/fixed.dmg"),target:join(parent,unit,".cache/b/l/m")});
 put(join(parent,"rdead/owner.json"),JSON.stringify({pid:11}));put(join(parent,"rlive/owner.json"),JSON.stringify({pid:22}));mkdirSync(join(parent,"runowned"),{recursive:true});
 const rows=[row("rdead"),row("rlive"),row("runowned")],state=table([...rows]);
 expect(releaseKilledTestImagesV1(folder,{...state.ports,alive:pid=>pid===22})).toEqual([rows[0]!.image]);
 expect(state.asked).toEqual([rows[0]!.target]);
}));
