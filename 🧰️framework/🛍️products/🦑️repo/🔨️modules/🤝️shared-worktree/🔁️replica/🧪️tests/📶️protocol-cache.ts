/** 📶️ Contract: the fleet protocol is read from every live origin at once and renewed in the background, so no publish round waits for the store to be asked about every origin one after the other; a stale answer is returned at once and the next one is fresh.
 * @see ../📶️protocol/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {PROTOCOL_CACHE_MILLISECONDS_V1,fleetProtocolV1,fleetReadsKindV1,fleetReadsReassertV1,mayReturnToActiveV1} from "../📶️protocol/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const fleet=(protocols:Readonly<Record<string,number|undefined>>):string=>{
 const store=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"protocol-cache-"));scratch.push(store);
 for(const [origin,protocol] of Object.entries(protocols)){
  const directory=join(store,"v1","origins",origin);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"attest.json"),"{}");
  if(protocol!==undefined)writeFileSync(join(directory,"protocol.json"),JSON.stringify({version:1,protocol}));
 }
 return store;
};

test("forty origins are read at once and the lowest advertised protocol wins, an origin without a file reads protocol 1",async()=>{
 const many:Record<string,number|undefined>={};
 for(let index=0;index<40;index++)many[`g1-m${String(index).padStart(2,"0")}`]=3;
 many["g1-m07"]=2;
 const store=fleet(many);
 expect(await fleetProtocolV1(store,"g1-own")).toBe(2);
 writeFileSync(join(store,"v1","origins","g1-m07","protocol.json"),JSON.stringify({version:1,protocol:3}));
 expect(await fleetProtocolV1(store,"g1-own")).toBe(3);
 rmSync(join(store,"v1","origins","g1-m31","protocol.json"));
 expect(await fleetProtocolV1(store,"g1-own")).toBe(1);
 expect(await fleetProtocolV1(store,"g1-m31")).toBe(3);
});

test("a stale answer is returned at once while one background read renews it",async()=>{
 const store=fleet({"g1-m01":1,"g1-m02":3}),start=Date.now();
 expect(await fleetReadsKindV1(store,"g1-own",start)).toBe(false);
 writeFileSync(join(store,"v1","origins","g1-m01","protocol.json"),JSON.stringify({version:1,protocol:3}));
 expect(await fleetReadsKindV1(store,"g1-own",start+1000)).toBe(false);
 expect(await fleetReadsKindV1(store,"g1-own",start+PROTOCOL_CACHE_MILLISECONDS_V1+1)).toBe(false);
 let fresh=false;
 for(let attempt=0;attempt<200&&!fresh;attempt++){await Bun.sleep(10);fresh=await fleetReadsKindV1(store,"g1-own",start+2*PROTOCOL_CACHE_MILLISECONDS_V1);}
 expect(fresh).toBe(true);
 expect(await fleetReadsReassertV1(store,"g1-own",start+2*PROTOCOL_CACHE_MILLISECONDS_V1)).toBe(true);
});

type Roster=Readonly<{liveSeconds:number;own:string;protocol:number;cases:readonly Readonly<{name:string;origins:Readonly<Record<string,Readonly<{protocol:number|null;ageSeconds:number;state?:string}>>>;lowest:number}>[];lifts:readonly Readonly<{name:string;state:string;protocol:number|null;allowed:boolean}>[]}>;
const roster=JSON.parse(readFileSync(join(import.meta.dirname,"🧫️fixtures","📶️roster.json"),"utf8")) as Roster;

test("the roster vectors give the same lowest protocol in TypeScript and in the Python model",async()=>{
 const result=Bun.spawnSync(["python3","-I",join(import.meta.dirname,"📶️roster.py"),join(import.meta.dirname,"🧫️fixtures","📶️roster.json")],{stdout:"pipe",stderr:"pipe"});
 expect(result.exitCode).toBe(0);
 for(const row of roster.cases){
  const store=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"protocol-roster-"));scratch.push(store);
  const now=Date.now();
  for(const [origin,state] of Object.entries(row.origins)){
   const directory=join(store,"v1","origins",origin);mkdirSync(directory,{recursive:true});
   writeFileSync(join(directory,"attest.json"),"{}");utimesSync(join(directory,"attest.json"),(now-state.ageSeconds*1000)/1000,(now-state.ageSeconds*1000)/1000);
   if(state.protocol!==null)writeFileSync(join(directory,"protocol.json"),JSON.stringify({version:1,protocol:state.protocol}));
   if(state.state==="retired")writeFileSync(join(directory,"retired.json"),"{}");
   if(state.state==="parked")writeFileSync(join(directory,"parked.json"),"{}");
  }
  expect({case:row.name,lowest:Math.min(roster.protocol,await fleetProtocolV1(store,roster.own,now))}).toEqual({case:row.name,lowest:row.lowest});
 }
});

test("the lift gate lets a parked or retired origin return to active only at the protocol of the fleet",()=>{
 for(const row of roster.lifts)expect({lift:row.name,allowed:mayReturnToActiveV1(row.state as "active"|"parked"|"retired",row.protocol)}).toEqual({lift:row.name,allowed:row.allowed});
});
