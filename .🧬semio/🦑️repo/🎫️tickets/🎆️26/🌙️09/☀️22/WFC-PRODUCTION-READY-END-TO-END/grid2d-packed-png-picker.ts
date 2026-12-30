/** 🖼️ Exercises the Grid2D PNG picker and undo on an already published WFC site. */
import assert from "node:assert/strict";
import { packedReceiptDigestV1 } from "./wfc-packed-receipt.ts";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { configure } from "@semio-tech/framework-time-travel-ts/testing/arguments";
import { verdict, verdicts } from "@semio-tech/framework-time-travel-ts/testing/report";
import { completePackedJourney } from "./packed-journey-verdicts.ts";
import { page, currentLocale } from "@semio-tech/framework-time-travel-ts/testing/state";
import { closePanels, resolveDomId } from "@semio-tech/framework-time-travel-ts/testing/chrome";
import { openHistory } from "@semio-tech/framework-time-travel-ts/testing/history";
import { clickCommandRow, fillStagedArgument, submitStagedVerb } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { readSitePromotionCandidateV1, SITE_MANIFEST } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import { runProbe } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧪️time-travel/🎪️run/🟦️.ts";
import site from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site/🔣️.json" with { type: "json" };
import { createWfcScenario } from "./wfc-browser-scenario.ts";

const folder = process.argv[2];
assert.ok(folder, "Pass the published packed WFC directory");
const root = resolve(folder), workspace = resolve(import.meta.dir, "../../../../../../..");
const manifestPath = join(root, SITE_MANIFEST);
const publicationManifestSha256 = packedReceiptDigestV1(await readFile(manifestPath));
const candidate = await readSitePromotionCandidateV1(root, publicationManifestSha256);
assert.ok(candidate.files.some(row => row.path === "grid2d/index.html"), "Packed Grid2D route required");
const editor = site.editors.find(row => row.variant === "grid2d");
assert.ok(editor?.example, "Grid2D example required");
const fixture = await readFile(join(workspace, "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🖼️tile-png-import.tsv"), "utf8");
const row = fixture.trim().split("\n").slice(1).map(line => line.split("\t")).find(columns => columns[0] === "ok");
assert.ok(row && row.length === 6, "Neutral successful PNG vector required");
const [, encoded, width, height, palette, pixels] = row;
const bytes = Buffer.from(encoded!, "base64");
const expectedMedia = { kind: "bitmap", width: Number(width), height: Number(height), palette: palette!.split(",").map(hex => ({ r: parseInt(hex.slice(0,2),16), g: parseInt(hex.slice(2,4),16), b: parseInt(hex.slice(4,6),16), a: parseInt(hex.slice(6,8),16) })), pixels };
const tileId = "png-acceptance-tile";

async function command(id: string, args: Record<string,string>) {
  await closePanels();
  assert.equal(await clickCommandRow(page, id), "ok", `Open ${id}`);
  for (const [key, value] of Object.entries(args)) assert.equal(await fillStagedArgument(page, key, value, "__unused__"), `${key}=${value}`, `Seat ${id}.${key}`);
}
async function submit(id: string) { assert.equal(await submitStagedVerb(page, id), "ok", `Submit ${id}`); }
async function snapshot() {
  await command("exportMedia", { format: "json" });
  const pending = page.waitForEvent("download", { timeout: 120000 });
  await submit("exportMedia");
  const download = await pending, stream = await download.createReadStream();
  assert.ok(stream, "JSON export stream required");
  const chunks: Buffer[] = [];
  for await (const chunk of stream) chunks.push(Buffer.from(chunk));
  return JSON.parse(Buffer.concat(chunks).toString("utf8")) as { tiles: { id: string; media: unknown }[]; [key: string]: unknown };
}
async function waitSnapshot(label: string, matches: (value: Awaited<ReturnType<typeof snapshot>>) => boolean) {
  const deadline = Date.now() + 60000;
  for (let attempt = 1; Date.now() < deadline; attempt++) {
    const value = await snapshot();
    if (matches(value)) return value;
    console.log(JSON.stringify({ locale: currentLocale, phase: label, attempt }));
    await page.waitForTimeout(1000);
  }
  throw new Error(`Timed out awaiting ${label} snapshot`);
}
async function pngPicker() {
  await command("create-tile", { id: tileId, weight: "2" });
  await submit("create-tile");
  const before = await waitSnapshot("created", value => value.tiles.some(tile => tile.id === tileId));
  assert.equal(before.tiles.filter(tile => tile.id === tileId).length, 1, "Fresh selected tile exists once");
  await command("chooseTilePng", { id: tileId });
  const row = page.locator('[id^=\"command.\"][id$=\".chooseTilePng\"]').first();
  const label = currentLocale === "de" ? "Kachel-PNG importieren" : "Import Tile PNG";
  assert.ok((await row.textContent() ?? "").includes(label), `Localized picker label (${currentLocale})`);
  const pending = page.waitForEvent("filechooser", { timeout: 15000 });
  await submit("chooseTilePng");
  const chooser = await pending;
  assert.equal(chooser.isMultiple(), false);
  const accept = await chooser.element().getAttribute("accept");
  assert.ok(accept?.includes(".png") && accept.includes("image/png"), "PNG picker filter required");
  await chooser.setFiles({ name: "tile.png", mimeType: "image/png", buffer: bytes });
  const after = await waitSnapshot("imported", value => isDeepStrictEqual(value.tiles.find(tile => tile.id === tileId)?.media, expectedMedia));
  const matches = after.tiles.filter(tile => tile.id === tileId);
  assert.equal(matches.length, 1);
  assert.deepEqual(matches[0]!.media, expectedMedia, "Exact imported PNG palette, alpha and pixels");
  const expected = structuredClone(before);
  expected.tiles.find(tile => tile.id === tileId)!.media = expectedMedia;
  assert.deepEqual(after, expected, "Only the selected tile media changed");
  await closePanels();
  if (!(await openHistory())) assert.ok(await openHistory(), "Open History for undo");
  const undoId = await resolveDomId("framework.history.undo.run") ?? await resolveDomId("framework.history.undo");
  assert.ok(undoId, "Undo control required");
  const undo = page.locator("[id=" + JSON.stringify(undoId) + "]").first();
  assert.ok(await undo.isEnabled(), "Undo must be enabled");
  await undo.click();
  assert.deepEqual(await waitSnapshot("undone", value => isDeepStrictEqual(value, before)), before, "Undo restores the entire original snapshot");
  verdict("grid2d.png-picker.import-and-undo", true);
  console.log(JSON.stringify({ locale: currentLocale, tileId, pngBytes: bytes.length, result: "import-and-undo-passed" }));
}

const original = createWfcScenario("grid2d", true);
const scenario = { ...original, stepNumbers: [108, 104], order: [108, 104], steps: { ...original.steps, 108: pngPicker } };
const { server, origin } = await serveStaticSite(root);
const controller = new AbortController();
const stop = () => controller.abort();
process.once("SIGINT", stop); process.once("SIGTERM", stop);
try {
  const route = new URL("/grid2d/", origin); route.searchParams.set("example", editor.example);
  configure(["--universal", "--serve", route.href, "--renderer", "react", "--locales", "en,de", "--only", "108,104,9"], join(import.meta.dir, "🗑️generated", "grid2d-png-picker"), controller.signal, scenario);
  const result = await runProbe(workspace);
  console.log(JSON.stringify({ publicationManifestSha256, result }));
  assert.ok(result.verdicts && !result.failed && !result.uncaught && !result.hard && result.invalidatedBy === null && completePackedJourney(controller.signal.aborted, verdicts, ["en", "de"], [108, 104, 9]), "PNG picker acceptance failed or omitted a required locale or step");
} finally {
  process.off("SIGINT", stop); process.off("SIGTERM", stop); server.closeAllConnections();
  await new Promise<void>(done => server.close(() => done()));
  await readSitePromotionCandidateV1(root, publicationManifestSha256);
}
