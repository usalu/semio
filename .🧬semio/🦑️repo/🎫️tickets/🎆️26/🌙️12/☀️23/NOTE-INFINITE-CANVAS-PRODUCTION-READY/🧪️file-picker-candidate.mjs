/** \u{1f4ce}\uFE0F Optional exact-candidate keyboard file-picker persistence journey. */
import { readFileSync } from "node:fs";
import { requireCandidateRelease } from "./\u{1f4e6}\uFE0Fcandidate-release.mjs";
import { blockElement, blocks, canonical, clearNote, journey, persisted, ready, scene, servedSiteIdentity, settled, state, stored } from "./\u{1f40d}\uFE0Fjourney-lib.mjs";

const expected = process.env.NOTE_CANDIDATE_ARTIFACT;
const candidateUrl = process.env.SEMIO_PROBE_URL;
const name = "picker-proof.bin";
const bytes = Buffer.from([0, 1, 2, 127, 128, 254, 255, 13, 10, 65, 66, 0]);

async function tabTo(page, target) {
  for (let i = 0; i < 160; i++) {
    if (await target.evaluateAll(nodes => nodes.some(node => node === document.activeElement))) return;
    await page.keyboard.press("Tab");
  }
  throw Error("The requested control is not reachable by keyboard traversal");
}

async function chooser(page) {
  const insert = page.locator("[data-ink-insert-button]").first();
  await tabTo(page, insert);
  await page.keyboard.press("Enter");
  const choose = page.getByRole("menuitem", { name: /^(Choose files|Dateien ausw\u00E4hlen)$/u });
  await choose.waitFor({ state: "visible", timeout: 8000 });
  for (let i = 0; i < 160 && !(await choose.evaluate(node => node === document.activeElement)); i++) await page.keyboard.press("ArrowDown");
  if (!(await choose.evaluate(node => node === document.activeElement))) throw Error("The file menuitem is not reachable by keyboard navigation");
  const pending = page.waitForEvent("filechooser", { timeout: 10000 });
  await page.keyboard.press("Enter");
  return pending;
}

async function assetBytes(asset) {
  if (!asset || typeof asset.data !== "string") throw Error("The file asset has no projected bytes");
  if (asset.data.startsWith("data:")) {
    const response = await fetch(asset.data);
    if (!response.ok) throw Error("The asset data URL was not readable");
    return Buffer.from(await response.arrayBuffer());
  }
  const value = asset.data;
  if (!/^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$/u.test(value)) throw Error("The asset does not contain a valid base64 payload");
  return Buffer.from(value, "base64");
}

await requireCandidateRelease(candidateUrl, expected, servedSiteIdentity);
const report = await journey("file-picker-candidate", async (page, tools) => {
  if (tools.artifact !== expected) throw Error("The release changed before opening the journey");
  await clearNote(page);
  await settled(page);
  const before = await canonical(page);
  const cancel = await chooser(page);
  tools.check("keyboard activation opens a multiple-file chooser", cancel.isMultiple());
  await cancel.setFiles([]);
  await settled(page);
  tools.check("empty Playwright chooser selection leaves the document unchanged", await canonical(page) === before);
  const beforeStore = await stored(page);
  const beforeIds = new Set((await blocks(page)).map(block => block.id));
  const selected = await chooser(page);
  tools.check("the chooser supports selecting files", selected.isMultiple());
  await selected.setFiles({ name, mimeType: "application/octet-stream", buffer: bytes });
  const deadline = Date.now() + 45000;
  let file, projected;
  while (Date.now() < deadline) {
    const current = await scene(page);
    const fresh = (current?.document?.blocks ?? []).filter(block => !beforeIds.has(block.id));
    if (fresh.length === 1 && fresh[0].widget === "note.file") {
      const metadata = state(fresh[0]);
      const asset = current.document.assets?.[metadata?.asset];
      if (asset) { file = fresh[0]; projected = { metadata, asset }; break; }
    }
    await page.waitForTimeout(150);
  }
  if (!file || !projected) throw Error("No single populated File block with its owned asset was projected");
  tools.check("the keyboard picker creates the named File widget", projected.metadata.name === name && projected.metadata.mime === "application/octet-stream" && projected.metadata.size === bytes.length, projected.metadata);
  tools.check("the projected owned asset has the exact bytes", (await assetBytes(projected.asset)).equals(bytes));
  await settled(page);
  const saved = await persisted(page, beforeStore.digest, 45000);
  tools.check("the local archive changed and settled", saved.records > 0 && saved.digest !== beforeStore.digest);
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready(page);
  const reloadDeadline = Date.now() + 45000;
  let restored, restoredAsset;
  while (Date.now() < reloadDeadline) {
    const current = await scene(page);
    restored = (current?.document?.blocks ?? []).find(block => block.id === file.id);
    const metadata = restored && state(restored);
    restoredAsset = current?.document?.assets?.[metadata?.asset];
    if (restored && restoredAsset) break;
    await page.waitForTimeout(150);
  }
  if (!restored || !restoredAsset) throw Error("The saved File block or its asset did not reopen");
  tools.check("the same file block and asset reopen", restored.widget === "note.file" && state(restored).name === name && state(restored).asset === projected.metadata.asset);
  tools.check("reopened projected bytes are exact", (await assetBytes(restoredAsset)).equals(bytes));
  const download = blockElement(page, file.id).getByRole("button", { name: /^(Download|Herunterladen)$/u });
  await download.waitFor({ state: "visible", timeout: 15000 });
  const pending = page.waitForEvent("download", { timeout: 20000 });
  await download.click();
  const result = await pending;
  const failure = await result.failure();
  const path = failure ? null : await result.path();
  tools.check("the reopened file downloads the exact original bytes and name", !!path && result.suggestedFilename() === name && readFileSync(path).equals(bytes), { failure });
  await tools.shot(page, "file-picker-reopened");
});
await requireCandidateRelease(candidateUrl, expected, servedSiteIdentity);
if (report.failed) process.exitCode = 1;
