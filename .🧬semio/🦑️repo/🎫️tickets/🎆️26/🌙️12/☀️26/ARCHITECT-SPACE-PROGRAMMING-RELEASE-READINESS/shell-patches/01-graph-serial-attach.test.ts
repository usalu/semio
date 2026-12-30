import {expect,test} from "bun:test";
const text=await Bun.file(process.env.SRC!).text();
const from=text.indexOf("const ENGINE_CALLS"),to=text.indexOf("/** 🔷 Builds windowInstanceId");
new Function(new Bun.Transpiler({loader:"ts"}).transformSync(text.slice(from,to).replace("export function","globalThis.supervised = function")))();
const supervised=(globalThis as any).supervised;
test("attaches one canvas at a time and reports each",async()=>{
 let active=0,most=0,done=0;
 const s=supervised({attachCanvas:async()=>{most=Math.max(most,++active);await Bun.sleep(10);active--;}},()=>{done++;},()=>{});
 await Promise.all([s.attachCanvas(),s.attachCanvas()]);expect([most,done]).toEqual([1,2]);
});
test("a trap is reported once and silences the session, another error passes",()=>{
 let traps=0,calls=0,fail:unknown=new WebAssembly.RuntimeError("unreachable");
 const s=supervised({attachCanvas:async()=>{},syncFromScenePack(){calls++;if(fail)throw fail;return 7;},renderFrame(){calls++;}},()=>{},()=>{traps++;});
 fail=Error("bad pack");expect(()=>s.syncFromScenePack()).toThrow("bad pack");fail=null;expect(s.syncFromScenePack()).toBe(7);
 fail=new WebAssembly.RuntimeError("unreachable");s.syncFromScenePack();s.renderFrame();s.syncFromScenePack();expect([traps,calls]).toEqual([1,3]);
});
