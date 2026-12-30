import {expect,test} from "bun:test";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-earlier-property-gate-cases.json";
import schema from "./ifc-earlier-property-gate.schema.json";
const turn=()=>new Promise<void>(resolve=>setTimeout(resolve,0));
function deferred(){let resolve!:()=>void;const promise=new Promise<void>(done=>resolve=done);return {promise,resolve};}
test("gate cases validate",()=>expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true));
for(const vector of cases)test(`serialized session gate: ${vector.scenario}`,async()=>{
 const {EarlierPropertySessionGate}=await import("./ifc-earlier-property-gate.ts"),gate=new EarlierPropertySessionGate(3),a=new AbortController(),b=new AbortController(),a2=new AbortController(),cleanup=deferred(),started:string[]=[],rejected:string[]=[],resolved:string[]=[];
 const run=(name:string,signal:AbortSignal)=>gate.run(signal,async owned=>{started.push(name);if(name==="a"){await new Promise<void>(done=>owned.addEventListener("abort",()=>done(),{once:true}));await cleanup.promise;owned.throwIfAborted();}return name;}).then(()=>{resolved.push(name);},()=>{rejected.push(name);});
 const first=run("a",a.signal);await turn();const second=run("b",b.signal);
 if(vector.scenario==="a-b-a"){a.abort();b.abort();const third=run("a2",a2.signal);await turn();expect(started).toEqual(["a"]);cleanup.resolve();await Promise.all([first,second,third]);}
 else{gate.retire();await turn();expect(started).toEqual(["a"]);cleanup.resolve();await Promise.all([first,second]);}
 expect(started).toEqual(vector.expectedStarted);expect(rejected.sort()).toEqual([...vector.expectedRejected].sort());expect(resolved).toEqual(vector.expectedResolved);
});

test("queued cancellation settles before active cleanup without opening another slot",async()=>{
 const {EarlierPropertySessionGate}=await import("./ifc-earlier-property-gate.ts"),gate=new EarlierPropertySessionGate(2),active=new AbortController(),queued=new AbortController(),cleanup=deferred();let started=false,settled=false;
 const first=gate.run(active.signal,async()=>{await cleanup.promise;return 1;});
 const second=gate.run(queued.signal,async()=>{started=true;return 2;}).catch(()=>{settled=true;});
 await turn();queued.abort();await turn();expect(settled).toBe(true);expect(started).toBe(false);
 await expect(gate.run(new AbortController().signal,async()=>3)).rejects.toThrow("ifc.session.busy");
 cleanup.resolve();await Promise.all([first,second]);expect(started).toBe(false);
});
