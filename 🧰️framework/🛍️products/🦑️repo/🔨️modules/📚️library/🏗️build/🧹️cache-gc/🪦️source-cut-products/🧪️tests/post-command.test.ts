import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { cacheArgumentsV1, runCacheLedgerCommandV1 } from "../../⌨️command/🟦️.ts";
import { collectSourceCutProductsForArgsV1 } from "../🟦️.ts";
import cases from "./post-command.json";

test("only cache gc parses and runs the source-cut postphase", async () => {
 const database = new Database(":memory:");
 try {
  for (const row of cases) {
   const expected = database.query("select ?1 = 'gc' and not ?2 as collect").get(row.args[0], Number(row.args.includes("--area=tools"))) as { collect: number };
   expect(Boolean(expected.collect)).toBe(row.collect);
   const calls: string[] = [], output: string[] = [];
   await collectSourceCutProductsForArgsV1(row.args, cacheArgumentsV1, async (language, dryRun) => { calls.push(`${language}:${dryRun}`); return "collected"; }, line => output.push(line));
   expect(calls).toEqual(row.collect ? ["en:true"] : []);
   expect(output).toEqual(row.collect ? ["collected"] : []);
  }
 } finally { database.close(); }
});

test("CAS status returns one JSON report without a generic cache syntax failure", async () => {
 const args = ["cas", "status", "--json", "--language=en"], output: string[] = [];
 const context = { workspace: "/", home: "/semio-test-absent-home", environment: { HOME: "/semio-test-absent-home", SEMIO_LANGUAGE: "en" }, partition: () => undefined, write: (line: string) => output.push(line) };
 const ports = { signal: new AbortController().signal, progress: async () => {} };
 expect(await runCacheLedgerCommandV1(args, context, ports)).toBe(0);
 await collectSourceCutProductsForArgsV1(args, cacheArgumentsV1, async () => { throw Error("unexpected collection"); }, line => output.push(line));
 expect(output).toHaveLength(1);
 expect(JSON.parse(output[0]!)).toMatchObject({ version: 1, objects: 0, bytes: 0 });
});
