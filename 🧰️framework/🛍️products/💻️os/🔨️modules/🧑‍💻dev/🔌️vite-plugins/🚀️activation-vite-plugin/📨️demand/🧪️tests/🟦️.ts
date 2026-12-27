import {expect,test} from "bun:test";
import {withComponentDemandTransportV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧩️demand/🟦️.ts";
import {requestCutComponentV1,materializeCutClosureV1,requireCutDemandV1,activationCutSourceRootV1} from "../🟦️.ts";
import Ajv from "ajv";
import {resolve} from "node:path";
import authorityCases from "./source-authority.json" with {type:"json"};
import authoritySchema from "./source-authority.schema.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

test("cut demand requires its retained source root without changing replay",()=>{
 const valid=new Ajv().compile(authoritySchema);expect(valid(authorityCases)).toBe(true);
 const oracle=new Ajv().compile({oneOf:[{type:"object",properties:{cut:{const:true},root:{type:"string",pattern:"^/"},replay:{type:"null"}},required:["cut","root","replay"]},{type:"object",properties:{cut:{const:false},root:{type:"null"}},required:["cut","root"]}]});
 const channel={name:"semio-component-demand-v1",endpoint:"http://127.0.0.1:1234",secret:"a".repeat(64)};
 for(const row of authorityCases){expect(oracle(row)).toBe(row.result!=="refuse");const root=row.root?.startsWith("/")?resolve(".","authority-fixture",row.root.slice(1)):row.root,replay=row.replay?resolve(".","authority-fixture",row.replay.slice(1)):undefined,options={cutDemand:row.cut?channel:undefined,cutSourceRoot:root??undefined,replaySourceRoot:replay};if(row.result==="refuse")expect(()=>activationCutSourceRootV1(options)).toThrow();else expect(activationCutSourceRootV1(options)).toBe(row.result==="cut"?root:row.result==="replay"?replay:undefined);}
});

const revision="a".repeat(64);

test("cut closure demands every declared ID before checking and publishing installed bytes",async()=>{
 const events:string[]=[];
 await withComponentDemandTransportV1(revision,fixture.closure,async id=>{events.push("demand:"+id);},async channel=>{
  await materializeCutClosureV1(fixture.closure,id=>requestCutComponentV1(channel,id,revision,new AbortController().signal),id=>{events.push("prepared:"+id);return true;},async id=>{events.push("served:"+id);return fixture.served.includes(id);},async id=>{events.push("publish:"+id);});
 });
 expect(events).toEqual(fixture.events);
});

test("cut demand rejects missing authority, unknown IDs, failed publication and aborted callers",async()=>{
 expect(()=>requireCutDemandV1(undefined)).toThrow();
 await withComponentDemandTransportV1(revision,["gis"],async()=>{},async channel=>{
  await expect(requestCutComponentV1(channel,"missing",revision,new AbortController().signal)).rejects.toThrow();
  await expect(requestCutComponentV1(channel,"gis","b".repeat(64),new AbortController().signal)).rejects.toThrow("409");
  const stop=new AbortController();stop.abort();await expect(requestCutComponentV1(channel,"gis",revision,stop.signal)).rejects.toThrow();
 });
 const events:string[]=[];await expect(materializeCutClosureV1(["gis"],async()=>{},()=>false,async()=>true,async()=>{events.push("publish");})).rejects.toThrow();expect(events).toEqual([]);
});
