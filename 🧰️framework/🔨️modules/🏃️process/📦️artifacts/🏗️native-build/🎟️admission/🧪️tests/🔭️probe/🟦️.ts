import { expect, test } from "bun:test";
import { createConnection } from "node:net";
import { admissionWouldWaitV1, startAdmissionBrokerV1 } from "../../🟦️.ts";
import vectors from "./🔣️.json" with { type: "json" };
import requests from "../🧫️fixtures/🔣️.json" with { type: "json" };
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import growthVectors from "./growth.json" with {type:"json"};

test("the probe decision follows the language-neutral vectors", () => {
  for (const row of vectors.cases) expect(admissionWouldWaitV1(row.state, row.waiting, row.candidate), row.name).toBe(row.wait);
});

test("the headroom reply is schema-first", () => {
  const check = new Ajv({ strict: true }).addSchema(schema).getSchema(`${schema.$id}#/definitions/HeadroomV1`)!;
  expect(check({ v: 1, op: "headroom", wait: true, predictedBytes: 6 * 1024 ** 3 })).toBe(true);
  expect(check({ v: 1, op: "headroom", wait: "yes" })).toBe(false);
});

test("probe reports grant growth without acquiring or queueing", async()=>{
 const db=new Database(":memory:"),GB=1024**3;
 try{for(const row of growthVectors){
  const oracle=db.query("select ?1=1 and ?2=0 and 6+?3>?4 as growth").get(Number(row.port),Number(row.fleetOnly),row.overheadGiB,row.parentGiB) as {growth:number};
  expect(Boolean(oracle.growth),row.name).toBe(row.growth);
  let acquisitions=0;
  const growth={local:()=>undefined,fleet:()=>[],acquire:async()=>{acquisitions++;return {granted:false as const,reason:"timeout" as const};}};
  const broker=await startAdmissionBrokerV1({physicalBytes:15*GB,totalBytes:16*GB,parentMemoryAllowanceBytes:row.parentGiB*GB,...row.port?{growth}:{},available:()=>16*GB,warden:()=>"calm",cancels:()=>[],history:new Map()});
  try{
   broker.registerPass({id:"wasm-release-00",profile:"release",target:"wasm32-wasip2",...row.fleetOnly?{placement:"fleet-only" as const}:{}});
   broker.observe({nonRustcBytes:row.overheadGiB*GB,swapOutBytesPerSecond:0});
   const reply=(await exchange(broker.endpoint,{...requests.requests.valid[0]!,op:"probe",crateTypes:["cdylib"],target:"wasm32-wasip2"})).row;
   expect(reply.growthRequired===true,row.name).toBe(row.growth);
   if(row.growth)expect(reply.wait,row.name).toBe(true);
   expect(acquisitions,row.name).toBe(0);
   expect(broker.stats(),row.name).toMatchObject({running:0,waiting:0});
  }finally{await broker.close();}
 }}finally{db.close();}
});

const exchange = (endpoint: string, message: object, keepOpen = false): Promise<{ row: Record<string, unknown>; close: () => void }> => new Promise((done, fail) => {
  const socket = createConnection(endpoint), timer = setTimeout(() => { socket.destroy(); fail(Error("broker silent")); }, 5000);
  let text = "";
  socket.on("error", fail);
  socket.on("connect", () => socket.write(JSON.stringify(message) + "\n"));
  socket.on("data", (chunk) => { text += chunk; const at = text.indexOf("\n"); if (at < 0) return; clearTimeout(timer); done({ row: JSON.parse(text.slice(0, at)), close: () => socket.destroy() }); if (!keepOpen) socket.destroy(); });
});

test("a live broker answers the probe without queueing the asker", async () => {
  const broker = await startAdmissionBrokerV1({ physicalBytes: 15 * 1024 ** 3, totalBytes: 16 * 1024 ** 3, available: () => 16 * 1024 ** 3, warden: () => "calm", cancels: () => [], history: new Map() });
  try {
    broker.registerPass({ id: "wasm-release-00", profile: "release", target: "wasm32-wasip2" });
    const facts = { ...requests.requests.valid[0]!, op: "probe", crateTypes: ["cdylib"], target: "wasm32-wasip2" };
    expect((await exchange(broker.endpoint, facts)).row).toEqual({ v: 1, op: "headroom", wait: false, predictedBytes: 6 * 1024 ** 3 });
    expect(broker.stats()).toMatchObject({ running: 0, waiting: 0 });
    const held = await exchange(broker.endpoint, { ...facts, op: "admit" }, true);
    expect(held.row).toEqual({ v: 1, op: "verdict", admitted: true });
    expect(broker.stats().running).toBe(1);
    const second = await exchange(broker.endpoint, { ...facts, crate: "semio_hub_other_component", op: "probe" });
    expect(second.row).toEqual({ v: 1, op: "headroom", wait: true, predictedBytes: 6 * 1024 ** 3 });
    expect(broker.stats()).toMatchObject({ running: 1, waiting: 0 });
    held.close();
  } finally { await broker.close(); }
});

test("the probe holds a unit the broker would hold back for the host: a warden at guard or danger, or less available memory than the unit and the margin need", async () => {
  const GB = 1024 ** 3, plain = { ...requests.requests.valid[0]!, op: "probe" };
  const cases: readonly Readonly<{ name: string; available: number; warden: "calm" | "guard" | "danger"; wait: boolean }>[] = [
    { name: "room and calm", available: 16 * GB, warden: "calm", wait: false },
    { name: "warden guard", available: 16 * GB, warden: "guard", wait: true },
    { name: "warden danger", available: 16 * GB, warden: "danger", wait: true },
    { name: "available memory below the margin", available: 1 * GB, warden: "calm", wait: true },
  ];
  for (const row of cases) {
    const broker = await startAdmissionBrokerV1({ physicalBytes: 15 * GB, totalBytes: 16 * GB, available: () => row.available, warden: () => row.warden, cancels: () => [], history: new Map() });
    try {
      broker.registerPass({ id: plain.pass, profile: "dev", target: "host" });
      expect((await exchange(broker.endpoint, plain)).row, row.name).toEqual({ v: 1, op: "headroom", wait: row.wait, predictedBytes: 6 * 1024 ** 3 });
      expect(broker.stats(), row.name).toMatchObject({ running: 0, waiting: 0 });
    } finally { await broker.close(); }
  }
});
