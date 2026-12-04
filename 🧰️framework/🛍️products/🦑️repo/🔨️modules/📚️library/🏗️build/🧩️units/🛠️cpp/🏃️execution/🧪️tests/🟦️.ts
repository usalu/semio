import {expect,test} from "bun:test";
import {cppHeadersDigestV1, cppInterfaceArtifactV1, normalizeCppV1, planCppUnitsV1, type CppProjectV1} from "../../🟦️.ts";
import {memoryUnitsStoreV1, runUnitsV1, type UnitsHostV1} from "../../../🏃️engine/🟦️.ts";
import {planUnitsV1, readUnitsPolicyV1} from "../../../🕸️graph/🟦️.ts";
import {sha256V1} from "../../../🔏️key/🟦️.ts";
import policyDocument from "../../../🔣️.json" with {type:"json"};
import cxx from "../../../⌨️command/🚏️plan/🧪️tests/🛠️cpp.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import runFixture from "./🔁️run.json" with {type:"json"};

test("native C++ header action preserves the shared lexical surfaces",()=>{
 for(const {source,normalized} of fixture.surfaces)expect(normalizeCppV1(source)).toBe(normalized);
});

test("C++ receipt replay requires a workspace-relative interface artifact", () => {
  const valid = {headers: {"include/example.hpp": "int number();"}, includeDirectories: [".", "include"]};
  expect(cppInterfaceArtifactV1(JSON.stringify(valid))).toEqual(valid);
  expect(cppInterfaceArtifactV1(JSON.stringify(runFixture.invalidArtifact))).toBeUndefined();
  expect(cppInterfaceArtifactV1(JSON.stringify({...valid, headers: JSON.parse('{"__proto__":42}')}))).toBeUndefined();
});

test("the retained C++ engine replays and repairs the same receipts as native", async () => {
  const files: Record<string, string> = {...cxx.files};
  const policy = readUnitsPolicyV1(policyDocument);
  const project = runFixture.project as CppProjectV1;
  const plan = planUnitsV1(planCppUnitsV1(project, {files: Object.keys(files), read: path => files[path]!}, {policy}));
  const store = memoryUnitsStoreV1();
  const digest = (path: string) => sha256V1(files[path]!);
  const host: UnitsHostV1 = {digest, execute: async ({unit, dependencies}) => {
    const outputs = sha256V1(JSON.stringify([...unit.sources.map(digest), ...unit.inputs.map(digest), ...dependencies.map(dep => dep.outputClosure)]));
    if (!unit.interface) {
      expect(cppInterfaceArtifactV1(dependencies[0]?.artifact)).toBeDefined();
      return {ok: true, outputs, interface: null, diagnostics: ""};
    }
    const headers = {"include/example.hpp": normalizeCppV1(files["include/example.hpp"]!)};
    return {ok: true, outputs, interface: cppHeadersDigestV1(headers), diagnostics: "", artifact: JSON.stringify({headers, includeDirectories: ["include"]})};
  }};
  const run = () => runUnitsV1(plan, policy, host, store, {only: [runFixture.only], concurrency: 2, signal: new AbortController().signal});
  let libraryKey = "";
  for (const row of runFixture.cases) {
    if ("path" in row && row.path && row.contents) files[row.path] = row.contents;
    const {units, ran, hit, cutoff} = await run();
    expect(units.map(unit => unit.id)).toEqual(runFixture.selected);
    expect({ran, hit, cutoff}).toEqual({ran: row.ran, hit: row.hit, cutoff: row.cutoff});
    libraryKey = units[0]!.key!;
    expect(cppInterfaceArtifactV1(store.receipt(libraryKey)?.artifact)).toBeDefined();
  }
  store.put({...store.receipt(libraryKey)!, artifact: JSON.stringify(runFixture.invalidArtifact)});
  expect((await run()).units.map(unit => unit.status)).toEqual(["ran", "hit"]);
});
