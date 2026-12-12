/** 📶️ Contract: the fleet protocol is read from every live origin at once and renewed in the background, so no publish round waits for the store to be asked about every origin one after the other; a stale answer is returned at once and the next one is fresh.
 * @see ../📶️protocol/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {PROTOCOL_CACHE_MILLISECONDS_V1,fleetProtocolV1,fleetReadsKindV1,fleetReadsReassertV1} from "../📶️protocol/🟦️.ts";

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
