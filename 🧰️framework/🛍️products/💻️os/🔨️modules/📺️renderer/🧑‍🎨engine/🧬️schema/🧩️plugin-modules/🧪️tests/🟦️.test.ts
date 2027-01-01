import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import cases from "./🔣️.json" with {type:"json"};
import schema from "../🔣️.json" with {type:"json"};
import { admittedDescriptorDependenciesV1, assertDescriptorIdentityV1 } from "../🟦️.ts";
import { withDescriptorLivenessV1 } from "../🫀️liveness.ts";

test("the shell descriptor boots only the declared owner and exact dependency edges", () => {
  const oracle = new Ajv2020({strict:false}).addSchema(schema).getSchema(schema.$id + "#/$defs/descriptorAuthority")!;
  for (const row of cases) {
    const edges = "dependencies" in row.manifest ? row.manifest.dependencies! : [];
    const expected = oracle(row.manifest) && row.manifest.pluginId===row.owner && new Set(edges.map(edge=>edge.pluginId)).size===edges.length;
    expect(expected).toBe(row.accepted);
    const admit=()=>{assertDescriptorIdentityV1(row.manifest,row.owner);return admittedDescriptorDependenciesV1(row.manifest);};
    if (expected) expect(admit()).toEqual(edges);
    else expect(admit).toThrow();
  }
});

test("descriptor liveness preserves cancellation even when the reader ignores it", async () => {
  const owner=new AbortController(), expected=new Error("owner retired");
  const started=Promise.withResolvers<void>();
  const pending=withDescriptorLivenessV1((_signal,progress)=>{progress();started.resolve();return new Promise<never>(()=>{});},owner.signal);
  await started.promise;
  owner.abort(expected);
  await expect(pending).rejects.toBe(expected);
});
