import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import catalog from "../../🔣️catalog.json" with { type: "json" };
import requests from "../../../🧭️invocation/📥️dependencies/🧪️tests/🔣️.json" with {type:"json"};
import dependencySchema from "../../../🧬️schema/📥️dependencies.json" with { type: "json" };
import { buildOperationRequiresV1 } from "../../🟦️.ts";
import { readBuildDependencyInvocationV1 } from "../../../🧭️invocation/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

const names = (requires: string): string[] => catalog.operations.filter((row) => (row as { requires?: string }).requires === requires).map((row) => row.name);

test("every operation declares what it needs, and the declaration is the one the CLI acts on", () => {
  expect(names("dependencies")).toEqual(fixture.requires.dependencies);
  expect(names("none")).toEqual(fixture.requires.none);
  for (const requires of ["dependencies", "none"] as const) for (const name of fixture.requires[requires]) expect(buildOperationRequiresV1(name), name).toBe(requires);
  expect(buildOperationRequiresV1("unknown-operation")).toBe(fixture.unknownOperation as "none" | "dependencies");
});

test("the build CLI derives its dependency provisioning from the declaration and keeps no list of its own", () => {
  const source = readFileSync(join(import.meta.dir, "../../../⌨️command/🏃️task/🤝️shared/🟦️.ts"), "utf8");
  expect(source).toContain(fixture.repoScript.ensureGateText);
  expect(source).not.toContain(fixture.repoScript.retiredText);
});

test("dependencies ensure is the whole-checkout provisioning request and refuses selections", () => {
  const oracle = new Ajv({ strict: true }).compile(dependencySchema);
  for (const row of requests.scopeCounts){
    const owners=Array.from({length:row.count},(_,index)=>String(index)),document={mode:"sync",selection:{kind:"scopes",owners}};
    expect(oracle(document)).toBe(row.valid);
    const read=()=>readBuildDependencyInvocationV1(["dependencies","sync",...owners.flatMap(owner=>["--scope",owner])]);
    if(row.valid)expect(read()).toEqual(document as ReturnType<typeof read>);else expect(read).toThrow();
  }
  for (const row of requests.ownerLengths){
    const owner=row.character.repeat(row.repeat),document={mode:"sync",selection:{kind:"scope",owner}};
    expect(oracle(document)).toBe(row.valid);
    const read=()=>readBuildDependencyInvocationV1(["dependencies","sync","--scope",owner]);
    if(row.valid)expect(read()).toEqual(document as ReturnType<typeof read>);else expect(read).toThrow();
  }
  for (const document of requests.refusedDocuments) expect(oracle(document)).toBe(false);
  for (const row of requests.cases.filter(row=>row.value.mode==="ensure")) {
    const selected = readBuildDependencyInvocationV1(row.args);
    expect(selected).toEqual(row.value as typeof selected);
    expect(oracle(selected)).toBe(true);
  }
  for (const args of requests.refused.filter(args=>args[1]==="ensure")) expect(() => readBuildDependencyInvocationV1(args), args.join(" ")).toThrow("Expected repo dependencies sync|lock --all|--scope <owner>");
});
