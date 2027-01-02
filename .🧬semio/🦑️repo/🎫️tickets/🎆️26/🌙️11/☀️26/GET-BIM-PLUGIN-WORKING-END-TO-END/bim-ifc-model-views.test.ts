import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { parseExpression } from "@babel/parser";
import { join, dirname } from "node:path";
import { pathToFileURL } from "node:url";
import vectors from "./bim-ifc-model-views.vectors.json";
import originalVectors from "./bim-ifc-header-preview.vectors.json";
import { prepareBimIfcModelViewsReleaseV1 } from "./bim-ifc-model-views-release-compose.ts";

const root = join(import.meta.dirname, "🗑️generated");
const { review, outputs } = await prepareBimIfcModelViewsReleaseV1();
const sha = (bytes: Uint8Array | string) => Bun.SHA256.hash(bytes, "hex");
const before = "ef7d3e71853f4ce942f81d1f72665296eda27ccb70791c03f464b418ae9d82a0";
const upstream = await Bun.file(join(root, "bim-candidate-source-1625.json")).json();
const layer = await Bun.file(join(import.meta.dirname, "bim-ifc-header-preview-shared-layer-review.json")).text();
expect(sha(layer)).toBe("05de44f1cfbe59f43c276d63a2b255440242567bc73f2980b1b4b14d188615e5");
const row = JSON.parse(layer).changes.find((entry: { after: string }) => entry.after === before);
const original = await Bun.file(join(root, "sheet-objects", before)).text();
expect(sha(original)).toBe(before);
const source = outputs.find(({ row }) => row.before === before)!.object;
const dependency = /from "([^"]+)"/u.exec(source)![1]!;
const registry = join(upstream.root, dirname(row.path), dependency);
expect(sha(await Bun.file(registry).bytes())).toBe("247ad3ea1c23566c9f5b9c540b6687d7593e3770e601d0f6997f08980c64fd1c");
const transpiled = new Bun.Transpiler({ loader: "ts" }).transformSync(source.replace(dependency, pathToFileURL(registry).href));
const { IFC_FILE_PREVIEW_PROVIDER_V1, readIfcHeaderPreviewV1 } = await import("data:text/javascript;base64," + Buffer.from(transpiled).toString("base64"));
const schema = new Ajv().compile(JSON.parse(outputs.find(({ row }) => row.path.endsWith(".json"))!.object));

const head = (description: string) => ["ISO-10303-21;", "HEADER;", description,
  "FILE_NAME('building.ifc','',(''),(''),'','','');",
  "FILE_SCHEMA(('IFC4'));", "ENDSEC;", "DATA;"].join("\n");

for (const row of vectors) test(row.name, () => {
  const values = row.entries.map(entry => "'" + entry.replaceAll("'", "''") + "'").join(",");
  const record = "FILE_DESCRIPTION((" + values + "),'2;1');";
  const parsed = readIfcHeaderPreviewV1(new TextEncoder().encode(head(record)));
  expect(parsed?.modelViews).toEqual(row.expected);
  expect(schema(parsed)).toBe(true);
  const probe = parseExpression("[" + JSON.stringify(row.entries) + ", '2;1']");
  expect(probe.type).toBe("ArrayExpression");
  using sql = new Database(":memory:");
  expect(sql.query("SELECT COUNT(DISTINCT value) AS count FROM json_each(?)").get(JSON.stringify(parsed.modelViews)))
    .toEqual({ count: row.expected.length });
  const preview = IFC_FILE_PREVIEW_PROVIDER_V1.inspect(new TextEncoder().encode(head(record)));
  const view = preview?.find((entry: { id: string }) => entry.id === "model-views");
  expect(view).toEqual(row.expected.length ? { id: "model-views", label: { en: "Model views", de: "Modellansichten" }, value: row.expected.join(", ") } : undefined);
});

test("the reviewed release adds exactly the preview parser and schema", () => {
  expect(review.changes.length).toBe(147);
  expect(sha(JSON.stringify(review) + "\n")).toBe("6e4ff4711500a507e79f394879eabd025a9b01d4c1cfd312ee3d8774e07d101b");
});

for (const row of originalVectors) test("previous preview fields remain correct for " + row.name, () => {
  const preview = readIfcHeaderPreviewV1(new TextEncoder().encode(row.head));
  if (preview === null) { expect(row.expected).toBeNull(); return; }
  const { modelViews, ...previous } = preview;
  expect(previous).toEqual(row.expected);
  expect(schema(preview)).toBe(true);
});
