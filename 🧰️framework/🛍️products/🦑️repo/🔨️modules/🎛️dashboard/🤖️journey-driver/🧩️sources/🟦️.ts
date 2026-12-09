import { expect } from "bun:test";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { test } from "../🧰️support/🟦️.ts";
import fixture from "../../🧪️tests/🧫️fixtures/🧭️journeys/🔣️.json" with { type: "json" };

const dashboard = resolve(import.meta.dir, "../..");

test("retained task log names match independent XXH3", () => {
  const history = fixture.retainedSessions;
  expect(history.archivePathHashes).toEqual(Array.from({ length: history.count }, (_, index) =>
    Bun.hash.xxHash3(history.idPrefix + String(index).padStart(3, "0")).toString(16).padStart(16, "0")));
});

test("the authored file test preserves options and a single literal file operand", () => {
  const route=fixture.testFileLaunch;
  const root=JSON.parse(readFileSync(join(dashboard,"../../../../..","📋️project.json"),"utf8"));
  const tool=root.metadata.semio.dashboard.tools.find((row:{id:string})=>row.id===route.toolId);
  expect(tool.command).toEqual(["repo","test-file"]);
  const texts=JSON.parse(readFileSync(join(dashboard,"../📚️library/🏗️build/🔬️test-file/📖️texts/🔣️.json"),"utf8")).messages;
  for(const locale of ["en","de"] as const){
    const fills={file:route.path,mode:"go",suite:"go-test",typecheck:"none",seconds:"900",extras:texts["plan.extra-selection"][locale].replace("{command}","go test .")};
    expect(texts["plan.row"][locale].replace(/\{(\w+)\}/gu,(_:string,key:keyof typeof fills)=>fills[key])).toBe(route.previewReceipt[locale]);
  }
  expect(tool.parameters[1]).toMatchObject({id:"file",kind:"text",required:true,valuePositional:true});
  for (const row of [...Object.values(route.cases), route.fleet]) {
    const mode=tool.parameters[0].values.find((choice:{id:string})=>choice.id===row.mode);
    expect(mode).toBeDefined();
    const args=[...tool.command.slice(1),...mode.args,route.path];
    expect(args).toEqual(row.argv);
    const actual=parseArgs({args:args.slice(1),options:{"dry-run":{type:"boolean"},"remote-only":{type:"boolean"}},allowPositionals:true});
    expect(actual.positionals).toEqual([route.path]);
    expect(actual.values["dry-run"]??false).toBe(row.mode==="preview");
    expect(actual.values["remote-only"]??false).toBe(row.mode==="fleet");
  }
});
