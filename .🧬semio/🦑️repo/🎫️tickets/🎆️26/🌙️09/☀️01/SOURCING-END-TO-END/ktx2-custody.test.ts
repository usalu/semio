import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./ktx2-custody.json";

test("format-dependent results require the exact renderer and context generation",()=>{
 using db=new Database(":memory:");const same=db.query("select (?1=?2 and ?3=?4) as matches");for(const c of fixture.cases){const row=same.get(c.rendererA,c.rendererB,c.contextA,c.contextB) as {matches:number};expect(Boolean(row.matches)).toBe(c.same);}
});

const batch=await Bun.file(import.meta.dir+"/ktx2-world-batch.py").text();const start=batch.indexOf("custody=r'''")+"custody=r'''".length;const end=batch.indexOf("'''\nput(root/",start);if(start<12||end<0)throw Error("missing staged custody");
const moduleUrl="data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(batch.slice(start,end))).toString("base64");const {createWorldGlbRootsV1,createWorldRendererScopeV1}=await import(moduleUrl);

test("preopen and two renderer consumers share source bytes until last lease",async()=>{
 let starts=0, finish!:(value:object)=>void, active!:AbortSignal;const retired:string[]=[];const roots=createWorldGlbRootsV1((url:string,signal:AbortSignal)=>{starts++;active=signal;return new Promise<object>(resolve=>{finish=resolve;});},(url:string)=>retired.push(url));
 const preopen=roots.retain(fixture.source);const first=roots.retain(fixture.source),second=roots.retain(fixture.source);const pending=roots.load(fixture.source);await Promise.resolve();expect(starts).toBe(1);const bytes={bytes:new Uint8Array([1,2,3])};finish(bytes);expect(await pending).toBe(bytes);expect(roots.read(fixture.source)).toBe(bytes);preopen();first();await Promise.resolve();expect(active.aborted).toBe(false);second();await Promise.resolve();expect(active.aborted).toBe(true);expect(retired).toEqual([fixture.source]);expect(()=>roots.read(fixture.source)).toThrow();
});

test("context retirement is exact to the renderer and disposes once",()=>{
 const contextA={}, contextB={};let pixelRatio=1;const canvasA=new EventTarget(),canvasB=new EventTarget();const rendererA={domElement:canvasA,getContext:()=>contextA,getPixelRatio:()=>pixelRatio};const a=createWorldRendererScopeV1(rendererA), b=createWorldRendererScopeV1({domElement:canvasB,getContext:()=>contextB});let disposedA=0,disposedB=0,updates=0;
 a.onRetire(()=>disposedA++);b.onRetire(()=>disposedB++);const stop=a.subscribe(()=>updates++);canvasA.dispatchEvent(new Event("webglcontextlost"));expect(a.current()).toBe(false);expect(b.current()).toBe(true);expect([disposedA,disposedB]).toEqual([1,0]);const lost=a.generation();pixelRatio=2;expect(rendererA.getPixelRatio()).toBe(2);expect(a.generation()).toBe(lost);canvasA.dispatchEvent(new Event("webglcontextrestored"));expect(a.current()).toBe(true);expect(a.generation()).toBeGreaterThan(lost);expect(updates).toBe(2);stop();a.close();b.close();expect([disposedA,disposedB]).toEqual([1,1]);
});

test("a retired pending source cannot be claimed by an A→B→A replacement",async()=>{
 const finish:((x:string)=>void)[]=[];const roots=createWorldGlbRootsV1((_url:string,_signal:AbortSignal)=>new Promise<string>(resolve=>finish.push(resolve)));const first=roots.retain("a");const old=roots.load("a");await Promise.resolve();first();await Promise.resolve();const second=roots.retain("a");const fresh=roots.load("a");await Promise.resolve();finish[0]!("stale");await expect(old).rejects.toHaveProperty("name","AbortError");finish[1]!("fresh");expect(await fresh).toBe("fresh");second();await Promise.resolve();
});

test("retry retains the exact existing leases while replacing only the failed source attempt",async()=>{
 let starts=0;const roots=createWorldGlbRootsV1(async()=>{starts++;if(starts===1)throw Error("offline");return "restored";});const first=roots.retain("a"),second=roots.retain("a");await expect(roots.load("a")).rejects.toThrow("offline");roots.resetFailed("a");expect(await roots.load("a")).toBe("restored");first();await Promise.resolve();expect(roots.read("a")).toBe("restored");second();await Promise.resolve();expect(roots.has("a")).toBe(false);
});

test("parse borrowers share the pending body and evict it after the last parse",async()=>{
 let starts=0;const roots=createWorldGlbRootsV1(async()=>({generation:++starts}));const release=roots.retain("a");const a=roots.borrow("a",new AbortController().signal),b=roots.borrow("a",new AbortController().signal);const [one,two]=await Promise.all([a,b]);expect(one.value).toBe(two.value);expect(starts).toBe(1);one.release();expect(roots.state("a")).toBe("ready");two.release();expect(roots.state("a")).toBe("evicted");const next=await roots.load("a");expect(starts).toBe(2);expect(next).not.toBe(one.value);release();await Promise.resolve();
});

test("an aborted parse borrower releases a later shared body without cancelling other owners",async()=>{
 let finish!:(value:object)=>void,transport!:AbortSignal;const roots=createWorldGlbRootsV1((_url:string,signal:AbortSignal)=>{transport=signal;return new Promise<object>(resolve=>{finish=resolve;});});const release=roots.retain("a"),cancel=new AbortController();const borrow=roots.borrow("a",cancel.signal);await Promise.resolve();cancel.abort(new DOMException("stopped","AbortError"));await expect(borrow).rejects.toHaveProperty("name","AbortError");expect(transport.aborted).toBe(false);finish({});await Promise.resolve();await Promise.resolve();expect(roots.state("a")).toBe("evicted");release();await Promise.resolve();
});

test("measured preopen budget evicts only unclaimed bytes and leaves active demand safe",async()=>{
 const roots=createWorldGlbRootsV1(async(url:string)=>new Uint8Array(url==="large"?10:4),()=>{},(value:Uint8Array)=>value.byteLength,6);const a=roots.retain("a"),b=roots.retain("b");await roots.load("a");expect(roots.retainedBytes()).toBe(4);await roots.load("b");expect(roots.retainedBytes()).toBe(4);expect(roots.state("a")).toBe("evicted");const large=roots.retain("large"),demand=roots.demand("large");await roots.load("large");expect(roots.state("large")).toBe("ready");expect(roots.retainedBytes()).toBe(10);demand();expect(roots.state("large")).toBe("evicted");expect(roots.retainedBytes()).toBe(0);a();b();large();await Promise.resolve();
});

test("a measurement failure is retryable and never strands pending custody",async()=>{let valid=false;const roots=createWorldGlbRootsV1(async()=>new Uint8Array(4),()=>{},(value:Uint8Array)=>{if(!valid)throw Error("measure");return value.byteLength;},10);const release=roots.retain("a");await expect(roots.load("a")).rejects.toThrow("measure");expect(roots.state("a")).toBe("failed");expect(roots.retainedBytes()).toBe(0);valid=true;roots.resetFailed("a");expect((await roots.load("a")).byteLength).toBe(4);release();await Promise.resolve();});
