import { test, expect } from "bun:test";
import { shardWorkerActorLoadingSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts";
import { pluginComponentBridgeSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";
test("opt-in compile observations enclose success and failure", async () => {
 const text=shardWorkerActorLoadingSource(); const part=text.slice(text.indexOf("async function traceCoreCompile"),text.indexOf("const coreModules ="));
 for(const enabled of [false,true]) {
  const logs: unknown[][]=[]; let now=0;
  const trace=new Function("coreStartupDiagnostics","console","performance",part+";return traceCoreCompile;")(enabled,{debug:(...args:unknown[])=>logs.push(args)},{now:()=>++now});
  expect(await trace("core",async()=>42)).toBe(42); await expect(trace("bad",async()=>{throw Error("failure")})).rejects.toThrow("failure");
  expect(logs.map(row=>row[1])).toEqual(enabled?["compile-start","compile-end","compile-start","compile-end"]:[]);
 }
 const bridge=pluginComponentBridgeSource("example");
 expect(bridge).toContain("instance-start"); expect(bridge).toContain("instance-end"); expect(bridge).toContain("factory.instantiate(getCore");
 const block=bridge.slice(bridge.indexOf("  const instantiateCore ="),bridge.indexOf("  const instance = await factory.instantiate"));
 for(const enabled of [false,true]) {
  const logs: unknown[][]=[], module={}; const names=new WeakMap([[module,"x.wasm"]]);
  const instantiate=new Function("traceStartup","coreNames","console","performance","WebAssembly",block+";return instantiateCore;")(enabled,names,{debug:(...args:unknown[])=>logs.push(args)},{now:()=>1},{instantiate:async()=>"instance"});
  if(enabled) { expect(await instantiate(module,{})).toBe("instance"); expect(logs.map(row=>row[1])).toEqual(["instance-start","instance-end"]); expect(logs[0]![2]).toBe("x.wasm"); }
  else expect(instantiate).toBeUndefined();
 }
});
