import { expect, test } from "bun:test";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { gunzipSync } from "fflate";
import ts from "typescript";
import fixture from "./forms-release-compression.json" with { type: "json" };
import { compressBrowserCore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/🟦️.ts";

test("the release distribution selects maximum gzip compression and keeps the core unchanged", async () => {
  const file = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🔌️components/🟦️.ts", import.meta.url);
  const source = ts.createSourceFile(file.pathname, await Bun.file(file).text(), ts.ScriptTarget.Latest, true);
  let options: ts.ObjectLiteralExpression | undefined;
  const visit = (node: ts.Node) => {
    if (ts.isCallExpression(node) && node.expression.getText(source) === "browserArtifactVitePlugin" && node.arguments[1] && ts.isObjectLiteralExpression(node.arguments[1])) options = node.arguments[1];
    ts.forEachChild(node, visit);
  };
  visit(source);
  const property = options?.properties.find((value): value is ts.PropertyAssignment => ts.isPropertyAssignment(value) && value.name.getText(source) === "gzipLevel");
  expect(property).toBeDefined();
  const levelFor = new Function("plan", `return (${property!.initializer.getText(source)})`);
  for (const row of fixture.profiles) expect(levelFor({profile:row.profile}) ?? null).toBe(row.level);

  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const folder = await mkdtemp(join(generated, "z-"));
  try {
    const raw = Uint8Array.from(fixture.core), input = join(folder, "c.wasm"), output = join(folder, "c.gz");
    await writeFile(input, raw);
    await compressBrowserCore(input, output, undefined, levelFor({profile:"release"}));
    const encoded = await readFile(output);
    expect(encoded[8]).toBe(fixture.releaseGzipExtraFlags);
    expect(gunzipSync(encoded)).toEqual(raw);
  } finally { await rm(folder, { recursive: true, force: true }); }
});
