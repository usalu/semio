import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Ajv from "ajv";
import schema from "./🧬️schema.json";
import fixture from "./🔣️.json";
import { sliceBootImportV1, enableSliceResolverProbeV1 } from "../🟦️.ts";

test("worker publishes each import before entering it and retains the failed phase", async () => {
  expect(new Ajv({strict:true}).validate(schema, fixture)).toBe(true);
  const events: unknown[] = [], order: string[] = [];
  const port = {postMessage: (event: unknown) => { events.push(event); order.push("report"); }};
  for (const row of fixture.imports) {
    const result = sliceBootImportV1(port, row.module, async () => {
      order.push("import");
      if (row.outcome === "error") throw new Error("fixture refusal");
      return row.module;
    });
    expect(order.at(-1)).toBe("report");
    if (row.outcome === "error") await expect(result).rejects.toThrow("fixture refusal");
    else expect(await result).toBe(row.module);
  }
  const db = new Database(":memory:");
  try {
    const statement = db.query("SELECT ? || ? AS phase");
    expect(events).toEqual(fixture.imports.map(row => ({type:"progress", phase:(statement.get("worker boot ", row.module) as {phase:string}).phase, done:0, total:0})));
    expect(order).toEqual(["report", "import", "report", "import"]);
  } finally { db.close(); }
});


test("boot phases fit the native pre-listener message bound", () => {
  const worker = readFileSync(new URL("../../👷️worker.ts", import.meta.url), "utf8");
  const beforeReporter = worker.slice(0, worker.indexOf("const reporter="));
  const phases = [...beforeReporter.matchAll(/sliceBootImportV1\(parentPort!,\"([^\"]+)\"/g)].map(match => match[1]);
  const policy = JSON.parse(readFileSync(resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧬️schema/graph-plan.json"), "utf8"));
  expect(phases.length).toBeGreaterThan(0);
  expect(new Set(phases).size).toBe(phases.length);
  expect(phases.length).toBeLessThanOrEqual(policy.definitions.Protocol.const.controlQueueFrames - 4);
});


test("native worker channel delivers the boot phase before a synchronous wait", async () => {
  const boot = new URL("../🟦️.ts", import.meta.url).href;
  const channel = new URL("../../🧵️process/🟨️.mjs", import.meta.url).href;
  const script = `import {sliceBootImportV1} from ${JSON.stringify(boot)}; import {parentPort} from ${JSON.stringify(channel)}; await sliceBootImportV1(parentPort,"blocked-fixture",async()=>{Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,10000)});`;
  const child = Bun.spawn([process.execPath, "-e", script], {env:{...process.env,SEMIO_SLICE_NATIVE_CHANNEL:"1"},stdin:"pipe",stdout:"pipe",stderr:"pipe"});
  const reader = child.stdout.getReader();
  let timeout: ReturnType<typeof setTimeout> | undefined;
  try {
    const received = await Promise.race([reader.read(), new Promise<never>((_, reject) => {timeout=setTimeout(()=>reject(new Error("boot progress was not delivered")),5000);})]);
    const line = new TextDecoder().decode(received.value).trim();
    expect(JSON.parse(line)).toEqual({type:"progress",phase:"worker boot blocked-fixture",done:0,total:0});
    expect(child.exitCode).toBeNull();
  } finally {
    if(timeout!==undefined)clearTimeout(timeout);
    child.kill();
    await child.exited;
    await reader.cancel();
  }
});


test("probe activation reports unavailable only when explicitly requested",()=>{
 const lines:string[]=[];let enabled=0;
 enableSliceResolverProbeV1(undefined,false,line=>lines.push(line));expect(lines).toHaveLength(0);
 enableSliceResolverProbeV1(undefined,true,line=>lines.push(line));expect(JSON.parse(lines[0]!.slice("[graph-resolver] ".length))).toMatchObject({operation:"activation",phase:"unavailable",sequence:0});
 enableSliceResolverProbeV1({enable:()=>enabled++,disable:()=>{}},true,line=>lines.push(line));expect(enabled).toBe(1);expect(lines).toHaveLength(1);
 expect(()=>enableSliceResolverProbeV1(undefined,true,()=>{throw Error("closed");})).not.toThrow();
});
