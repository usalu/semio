import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import policy from "../mcp-catalog-flight.json";
import policySchema from "../mcp-catalog-flight.schema.json";
import { Database } from "bun:sqlite";
import { join } from "node:path";
import { tryStageMcpCatalogV1, coalesceMcpCatalogV1, mcpCatalogFingerprintV1 } from "../mcp-catalog-stage.ts";
import cases from "./mcp-catalog-stage.json" with { type: "json" };

test.each(cases)("$name", async row => {
  using db = new Database(":memory:");
  const oracle = db.query(`
    WITH screen AS (
      SELECT :configured = 'exact' AND :target = 'exact' AND :mode = 'prototype'
        AND NOT :held AND :interruption <> 'before' AS lookups
    ), prepared AS (
      SELECT lookups, lookups AND :provider = 'exact' AND :interruption <> 'provider' AS stages FROM screen
    )
    SELECT lookups, stages, CASE
      WHEN :interruption = 'before' OR (lookups AND :interruption = 'provider') OR (stages AND :interruption = 'stage') THEN 'aborted'
      WHEN stages AND :interruption = 'wrong-root' THEN 'different'
      WHEN stages THEN 'true'
      ELSE 'false'
    END AS result FROM prepared
  `);
  expect(oracle.get({
    ":configured": row.configured, ":target": row.target, ":provider": row.provider, ":mode": row.mode,
    ":held": +row.held, ":interruption": row.interruption,
  })).toEqual({ lookups: row.lookups, stages: row.stages, result: String(row.result) });

  const workspace = process.cwd(), publication = join(workspace, "catalogue");
  const project = "@semio/example", generateTarget = "generate", declared = `${project}:${generateTarget}`;
  const configured = row.configured === "none" ? undefined : row.configured === "relative" ? "catalogue" : publication;
  const catalogTarget = row.target === "missing" ? undefined : declared;
  const target = `${row.target === "other" ? "unrelated" : declared}:${row.mode}`;
  const controller = new AbortController();
  if (row.interruption === "before") controller.abort();
  let lookups = 0, stages = 0;
  let result: boolean | string;
  try {
    result = await tryStageMcpCatalogV1({ workspace, configured, target, catalogTarget, mode: row.mode, held: row.held, signal: controller.signal }, {
      provider: async (ownerWorkspace, ownerPublication) => {
        lookups++;
        expect([ownerWorkspace, ownerPublication]).toEqual([workspace, publication]);
        if (row.interruption === "provider") controller.abort();
        if (row.provider === "missing") return undefined;
        return { project, generateTarget: row.provider === "other-target" ? "elsewhere" : generateTarget, publication: { outputRoot: row.provider === "other-root" ? "other" : "catalogue" } };
      },
      stage: async () => {
        stages++;
        if (row.interruption === "stage") controller.abort();
        return row.interruption === "wrong-root" ? join(workspace, "other") : publication;
      },
    });
  } catch (error) {
    if (error === controller.signal.reason) result = "aborted";
    else {
      expect((error as Error).message).toContain("different publication");
      result = "different";
    }
  }
  expect({ result, lookups, stages }).toEqual({ result: row.result, lookups: row.lookups, stages: row.stages });
});

test("concurrent catalog requests share preparation and verify each receipt", async () => {
 let current=false,builds=0,checks=0,flight:Promise<void>|undefined;
 const schedule=async (work:(signal:AbortSignal)=>Promise<void>)=>{if(!flight)flight=work(new AbortController().signal).finally(()=>{flight=undefined;});await flight;};
 const run=()=>coalesceMcpCatalogV1(new AbortController().signal,async()=>{checks++;return current;},schedule,async()=>{builds++;await new Promise(r=>setTimeout(r,5));current=true;});
 await Promise.all([run(),run(),run(),run()]);
 using db=new Database(":memory:");expect(db.query("select 1 builds, 4 consumers").get()).toEqual({builds,consumers:4});expect(checks).toBe(5);
});

test("a stale receipt after a shared run triggers a fresh attempt", async () => {
 let builds=0,checks=0;
 await coalesceMcpCatalogV1(new AbortController().signal,async()=>++checks>=4,async work=>work(new AbortController().signal),async()=>{builds++;});
 expect(builds).toBe(2);expect(checks).toBe(4);
});

test("cancellation while observing a receipt cannot return success",async()=>{
 const controller=new AbortController();let scheduled=0;
 await expect(coalesceMcpCatalogV1(controller.signal,async()=>{controller.abort();return true;},async work=>{scheduled++;await work(controller.signal);},async()=>{})).rejects.toBeDefined();
 expect(scheduled).toBe(1);
});

test("a failed producer does not become a reusable success",async()=>{
 const error=new Error("catalog failure");
 await expect(coalesceMcpCatalogV1(new AbortController().signal,async()=>false,async work=>work(new AbortController().signal),async()=>{throw error;})).rejects.toBe(error);
});

test("catalog sharing requires the same runtime, authority and verified environment",()=>{
 const base=mcpCatalogFingerprintV1("bun",["--scope","read"],[["PATH","a"]]);
 expect(base).toBe(mcpCatalogFingerprintV1("bun",["--scope","read"],[["PATH","a"]]));
 expect(base).not.toBe(mcpCatalogFingerprintV1("bun",["--scope","write"],[["PATH","a"]]));
 expect(base).not.toBe(mcpCatalogFingerprintV1("other",["--scope","read"],[["PATH","a"]]));
 expect(mcpCatalogFingerprintV1("bun",[],undefined)).not.toBe(mcpCatalogFingerprintV1("bun",[],undefined));
});

test("flight policy satisfies its schema",()=>{expect(new Ajv2020().compile(policySchema)(policy)).toBe(true);});
