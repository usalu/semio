import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {loadGenerationGraphV1,serveNativeCurrentCatalogueV1,type GenerationHostV1} from "../../../🔌️load/🟨️.mjs";
import rows from "./🔣️.json";
import schema from "./🧬️.json";

test("the Original attempts the native catalogue only for a complete eligible current read",async()=>{
 const oracle=new Database(":memory:");
 expect(new Ajv({strict:true}).compile(schema)(rows)).toBe(true);
 try{
  for(const row of rows){
   const order:string[]=[],notices:unknown[]=[];
   const retained=Error("retained reader reached"),stop=Error("original notification cancelled generation");
   const control=new AbortController();
   const host={
    signal:control.signal,
    async preflight(){order.push("preflight");},
    assertFormat(){order.push("format");},
    async identity(){order.push("identity");return "a".repeat(64);},
    async implementationRows(){order.push("implementation");return [];},
    async implementation(){order.push("implementation");return {mode:"retained" as const,rows:[]};},
    scope(full:boolean){order.push(full?"whole":"partial");},
    async withShared(){order.push("shared");throw retained;},
    async release(){order.push("release");},
    say(key:string,fields:unknown){notices.push([key,fields]);}
   };
   const answer=["a","c"],options={
    policy:row.current?"current":"fresh",lean:true,
    ...(row.closure?{closure:["a"]}:{}),
    ...(row.selection?{selection:{kind:"all"}}:{}),
    ...(row.pin?{pin:{}}:{}),
    ...(row.seed?{seed:{}}:{}),
    async catalogue(){throw Error("the retained catalogue must remain inside its own Store");},
   };
   const expected=oracle.query("select ?1 and not(?2 or ?3 or ?4 or ?5) admitted").get(
    +row.current,+row.closure,+row.selection,+row.pin,+row.seed) as {admitted:number};
   const load=loadGenerationGraphV1 as (host:GenerationHostV1,options:object)=>Promise<{graph:unknown}>;
   const result=await (async()=>{
    if(row.outcome!=="guarded"){
     const native=await serveNativeCurrentCatalogueV1(host,async implementation=>{
      order.push("native");
      expect(implementation).toEqual({mode:"retained",rows:[]});
      if(row.outcome==="cancel"){control.abort(stop);return undefined;}
      if(row.outcome==="fallback")return undefined;
      return{graph:answer,generation:7,owners:2,modifiedMs:row.id==="stale"?null:Date.now()-4000,stale:row.id==="stale"};
     });
     if(native!==undefined)return native;
    }
    return (await load(host as unknown as GenerationHostV1,options)).graph;
   })().catch(error=>error);
   expect(order.includes("native"),row.id).toBe(Boolean(expected.admitted));
   if(expected.admitted)expect(order.slice(0,4),row.id).toEqual(["preflight","format","implementation","native"]);
   else expect(order.slice(0,2),row.id).toEqual(["preflight","identity"]);
   if(row.outcome==="answer"){
    expect(result,row.id).toEqual(answer);
    expect(order.at(-1),row.id).toBe("native");
    expect(notices[0],row.id).toEqual([row.id,{generation:7}]);
    expect(notices.length,row.id).toBe(row.id==="current"?2:1);
    expect(order.includes("shared"),row.id).toBe(false);
   }else if(row.outcome==="cancel"){
    expect(result,row.id).toBe(stop);
    expect(order.includes("shared"),row.id).toBe(false);
    expect(notices,row.id).toEqual([]);
   }else{
    expect(result,row.id).toBe(retained);
    expect(order.at(-1),row.id).toBe("shared");
    expect(notices,row.id).toEqual([]);
   }
  }
 }finally{oracle.close();}
});
