import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { parseArgs } from "node:util";
import Ajv from "ajv";
import { componentInvocationArgumentsV1 } from "../📋️contract/🟦️.ts";
import argsCases from "./🔣️component-args.json" with {type:"json"};
import argsSchema from "./📐️component-args.json" with {type:"json"};

const driver = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
const script = readFileSync(new URL("../📜️script.ts", import.meta.url), "utf8");
const body = (name: string): string => {
  const start = driver.indexOf(`export async function ${name}`);
  expect(start).toBeGreaterThan(0);
  const next = driver.indexOf("\n/** ", start);
  return driver.slice(start, next < 0 ? undefined : next);
};

test("the component route can request a fresh Cargo lane without replacing the emitter selection", () => {
  expect(new Ajv({strict:true,allowUnionTypes:true}).compile(argsSchema)(argsCases)).toBe(true);
  for (const row of argsCases) {
    let independent: unknown = null;
    try {
      const {values, tokens} = parseArgs({args:row.args, tokens:true, options:{manifest:{type:"string"}, "published-emitter":{type:"string"}, "fresh-lane":{type:"boolean"}}});
      if (values.manifest && new Set(tokens.map(token=>token.kind==="option"?token.name:token.kind)).size===tokens.length) {
        independent = {manifest:values.manifest, ...(values["published-emitter"]===undefined?{}:{publishedEmitter:values["published-emitter"]}), freshLane:values["fresh-lane"]===true};
      }
    } catch {}
    expect(independent).toEqual(row.expected);
    if (row.expected === null) expect(() => componentInvocationArgumentsV1(row.args)).toThrow();
    else expect(componentInvocationArgumentsV1(row.args)).toEqual(row.expected);
  }
  expect(script).toContain("freshLane: component.freshLane");
  expect(body("buildComponentClosureV1")).toContain("freshLane: options.freshLane");
  expect(driver).toContain("fresh:options.freshLane");
});

test("every component build entry prepares declared crate preparations before the driver admits sources", () => {
  for (const name of ["buildComponentClosureV1", "describeComponentsV1"]) {
    const entry = body(name), prepare = entry.indexOf("await prepareComponentOwnersV1("), run = entry.indexOf("runRepositoryComponentDriverV1(");
    expect(prepare).toBeGreaterThan(0);
    expect(prepare).toBeLessThan(run);
  }
});

test("component owner preparation reuses the Cargo owner preparation and names no generator", () => {
  const helper = driver.split("async function prepareComponentOwnersV1")[1]!.split("\n}\n")[0]!;
  expect(helper).toContain("prepareCargoWorkspaceInvocation(");
  expect(helper).toContain("componentOwnerPreparationArgumentsV1(pass)");
  expect(driver).not.toContain("prepareCargoOwners?");
  expect(driver).not.toMatch(/graph-generate|composition-prepare|📜️script\.ts"?,\s*\["composition/u);
});

test("a requested prototype snapshot uses the same proved source root as a release build", () => {
  const entry = body("buildComponentClosureV1");
  expect(entry).toContain("snapshotSources: options.snapshotSources");
  const rooted = driver.split("async function runRepositoryComponentDriverV1")[1]!.split("\n}\n")[0]!;
  expect(rooted).toContain('mode !== "release" && !options.snapshotSources');
  expect(rooted).toContain('typeof options.snapshotSources === "string"');
  expect(rooted).toContain('declared !== repoRoot && requested !== undefined && requested !== declared');
  expect(rooted).toContain('const root = requested ??');
  expect(rooted).toContain('checkoutSnapshotOfV1(requested, repoRoot)');
  expect(rooted).toContain('lstatSync(requested).isDirectory()');
  const capture = rooted.indexOf("captureCheckoutSnapshotV1(");
  const proof = rooted.indexOf("requireCheckoutSnapshotRootV1(root, repoRoot)");
  const run = rooted.indexOf("runRepositoryComponentDriverRootedV1(repoRoot,root");
  expect(capture).toBeGreaterThan(0);
  const hold = rooted.indexOf("holdCheckoutSnapshotV1(repoRoot, basename(root))");
  expect(hold).toBeGreaterThan(capture);
  expect(proof).toBeGreaterThan(hold);
  expect(run).toBeGreaterThan(proof);
});
