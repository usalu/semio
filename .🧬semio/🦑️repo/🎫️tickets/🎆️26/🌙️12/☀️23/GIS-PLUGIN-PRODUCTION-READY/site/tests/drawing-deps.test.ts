/** 🧪 Checks the authored dependency authority used when the DWG drawing exporter is prepared. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { test } from "bun:test";
import Ajv from "ajv";

const owner = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio");
const conversions = resolve(owner, "🧩️composition/🔗️conversions");
const { admitSemioConversionsV1, renderConversionDependenciesV1 } = await import(pathToFileURL(resolve(conversions, "🟦️.ts")).href);

test("DWG model edges survive conversion dependency preparation", () => {
  const definition = JSON.parse(readFileSync(resolve(conversions, "🔣️.json"), "utf8"));
  const schema = JSON.parse(readFileSync(resolve(conversions, "🧬️schema/🔣️.json"), "utf8"));
  assert.equal(new Ajv({ strict: true }).validate(schema, definition), true);
  const authority = admitSemioConversionsV1(definition);
  const drawing = authority.conversions.find(({ subset, direction }) => subset === "drawing" && direction === "export");
  assert.ok(drawing);
  const manifest = readFileSync(resolve(owner, drawing.manifest), "utf8");
  const generated = renderConversionDependenciesV1(drawing, manifest);
  const parsed = Bun.TOML.parse("[dependencies]\n" + generated) as { dependencies: Record<string, unknown> };
  for (const name of ["semio-s-artifact-stdio-dwg-snapshot-objects", "semio-s-artifact-stdio-dwg-snapshot-objects-entities"]) {
    assert.deepEqual(parsed.dependencies[name], { workspace: true }, name);
  }
  assert.equal(manifest.split("# 🧩️ Capability Dependencies\n")[1]?.split("# /🧩️ Capability Dependencies")[0], generated + "\n");
});
