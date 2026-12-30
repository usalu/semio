import { expect,test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import vectors from "./ifc-release-cut-vectors.json";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json";
import { rootDevPlaygroundRequestV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts";
import { requireOwnedPlaygroundSourceCutRequestV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import { requirePreparedRendererCutV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts";
test("exact IFC release cut requests match real parser and independent schema oracle", () => {
  const validate = new Ajv({strict:false}).compile(schema.$defs.PlaygroundRequest);
  for (const row of vectors) { expect(!!rootDevPlaygroundRequestV1(row.argv)).toBe(row.accepted); expect(!!validate(row.request)).toBe(row.accepted); }
  expect(rootDevPlaygroundRequestV1(["dev","playground","stdio-ifc-4x3","react","release","--source-cut","--source-cut"])).toBeNull();
});
test("parser admission never creates a held-cut or prepared-renderer identity", () => {
  const fake = { sourceRoot: "/tmp", sourceDigest: "a".repeat(64), variant: "stdio-ifc-4x3", renderer: "react", profile: "release" };
  expect(() => requireOwnedPlaygroundSourceCutRequestV1({} as never, fake)).toThrow();
  expect(() => requirePreparedRendererCutV1(fake, {} as never, {} as never)).toThrow();
});
test("other declared routes retain their original schema decisions", () => {
  const file = new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json", import.meta.url);
  const original = JSON.parse(readFileSync(file, "utf8")), ajv = new Ajv({strict:false});
  const baseline = ajv.compile(original.$defs.PlaygroundRequest), candidate = ajv.compile(schema.$defs.PlaygroundRequest);
  for (const variant of ["layout","bim","flow","stdio-xlsx","other"]) for (const renderer of ["react","wgpu","native"]) for (const profile of ["prototype","release"]) for (const extra of [{},{sourceCut:true},{sourceCut:true,sourceCutDigest:"a".repeat(64)},{sourceCut:true,signedLayoutFixture:true}]) {
    const request = {variant, renderer, profile, ...extra}; expect(!!candidate(request)).toBe(!!baseline(request));
  }
});
