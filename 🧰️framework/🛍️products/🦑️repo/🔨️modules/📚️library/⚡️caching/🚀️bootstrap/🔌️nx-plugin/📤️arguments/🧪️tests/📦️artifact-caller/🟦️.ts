import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { readNativeCallerAuthorityV1 } from "../../../../../📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {
  checkScriptInvocation,
  createScriptProcessEnvelope,
  withScriptProcessEnvelope,
} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/📥️native-caller.json", import.meta.url), "utf8"));
const nativeSchema = JSON.parse(readFileSync(new URL("../../🧬️schema/📥️native-caller.json", import.meta.url), "utf8"));
const buildSchema = JSON.parse(readFileSync(new URL("../../../../../../🏗️build/🧬️schema/📥️caller.json", import.meta.url), "utf8"));
const vectors = JSON.parse(readFileSync(new URL("../🧫️fixtures/📥️artifact-caller.json", import.meta.url), "utf8"));
const vectorSchema = JSON.parse(readFileSync(new URL("../🧫️fixtures/📥️artifact-caller.schema.json", import.meta.url), "utf8"));

/** 🧰️ The issued suite artifact stays on the original native caller and is checked by both schema engines. */
test("artifact scoped issued native caller retains exact authority", async () => {
  const ajv = new Ajv({ strict: true });
  expect(ajv.validate(vectorSchema, vectors)).toBe(true);
  for (const row of vectors) {
    const selection = ["repo", "run", "example:test"];
    const caller = {
      workspaceRoot: "/repo",
      codeRoot: "/repo",
      arguments: selection,
      buildMode: "prototype",
      native: structuredClone(fixture.resources),
      selection,
      ...(row.role === "build" ? { tool: "nx", launches: [selection] } : {}),
      ...(Object.hasOwn(row, "artifacts") ? { artifacts: row.artifacts } : {}),
      ...(row.extra ? { unrelated: true } : {}),
    };
    expect(ajv.validate(row.role === "build" ? buildSchema : nativeSchema, caller), row.id).toBe(row.accepted);
    const policy = { version: 1 as const, owner: "artifact-caller-law", maximumElapsedMilliseconds: 10_000 };
    const envelope = createScriptProcessEnvelope(policy, caller, Date.now());
    await withScriptProcessEnvelope(envelope, async original => {
      checkScriptInvocation(original);
      const before = JSON.stringify(original.capabilities);
      if (row.accepted) {
        const projected = readNativeCallerAuthorityV1(original.capabilities);
        expect(projected.original).toBe((original.capabilities) as never);
        expect(projected.artifactDirectory).toBe(caller.native.artifactDirectory);
      } else {
        expect(() => readNativeCallerAuthorityV1(original.capabilities), row.id).toThrow();
      }
      expect(JSON.stringify(original.capabilities)).toBe(before);
    });
  }
});
