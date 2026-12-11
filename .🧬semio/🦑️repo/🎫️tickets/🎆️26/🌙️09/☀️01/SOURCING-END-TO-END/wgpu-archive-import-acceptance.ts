import { strict as assert } from "node:assert";
import type { Page } from "playwright";
import { curatedStepper, type CuratedProjectionWindow } from "./wgpu-curated-address.ts";
import { decodeDocumentArchiveBytes } from "../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts";

type Hit = { controlId: string; rect: [number, number, number, number] };

/** 📥️ Reopens a real export after changing its curated count through the WGPU UI. */
export async function archiveImportAcceptance(page: Page, exported: { name: string; bytes: Buffer }) {
  const chrome = async () => page.evaluate(async () => JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()));
  const toggle = "framework.window.sourcingPool.engagement.toggle";
  const toggleActions = async () => {
    await page.waitForFunction(async id => JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()).hits.some((hit: Hit) => hit.controlId === id), toggle, { timeout: 30_000 });
    const hits = (await chrome()).hits.filter((hit: Hit) => hit.controlId === toggle) as Hit[];
    assert.equal(hits.length, 1);
    const [x, y, w, h] = hits[0]!.rect;
    assert.ok(w > 0 && h > 0);
    await page.mouse.click(x + w / 2, y + h / 2);
  };
  const action = (id: string) => page.locator('[data-semio-wgpu-accessibility] [data-node-key$="action.' + id + '"]');
  const activate = async (id: string) => {
    const target = action(id);
    await target.waitFor({ state: "attached", timeout: 30_000 });
    assert.equal(await target.count(), 1);
    await target.press("Enter");
  };
  const tree = async (): Promise<CuratedProjectionWindow[]> => (await page.evaluate(async () => JSON.parse(await (window as any).semioWgpuIntrospection.dumpAccessibility()))).windows;
  const source = curatedStepper(await tree(), /sourcing.?pool/iu, "beam-kvh-c24", "curated");
  const count = page.locator('[data-semio-wgpu-accessibility] [data-node-key]').and(page.locator('[data-window="' + source.window + '"]')).and(page.locator('[data-node-key="' + source.node.key + '"]'));
  await count.waitFor({ state: "attached", timeout: 30_000 });
  assert.equal(await count.count(), 1);
  const original = Number(source.node.valueNow);
  assert.ok(Number.isSafeInteger(original) && original > 0, "A nonzero curated count is required");
  const { name, bytes } = exported;
  assert.match(name, /^curation-\d{8}T\d{6}Z\.semio-archive$/u);
  assert.ok(Buffer.isBuffer(bytes) && bytes.length > 0);
  const archive = decodeDocumentArchiveBytes(bytes);
  assert.equal(archive.members.filter(member => member.owner.slot === "catalog" && member.reference.artifact_kind === "s.stdio.semio" && member.reference.standard === "v1" && member.reference.subset === "kit").length, 1);
  await count.focus(); await count.fill("0"); await count.press("Enter");
  await page.waitForFunction(({ windowId, key }) => [...document.querySelectorAll<HTMLElement>('[data-semio-wgpu-accessibility] [data-node-key]')].some(node => node.dataset.window === windowId && node.dataset.nodeKey === key && node.getAttribute("aria-valuenow") === "0"), { windowId: source.window, key: source.node.key }, { timeout: 30_000 });
  await toggleActions();
  const chooserWait = page.waitForEvent("filechooser", { timeout: 30_000 }); void chooserWait.catch(() => undefined);
  await activate("importArtifactDocument");
  const chooser = await chooserWait;
  await chooser.setFiles({ name, mimeType: "application/vnd.semio.document-archive", buffer: bytes });
  const restored = await page.waitForFunction(async ({ windowId, key, expected }) => {
    const projection = JSON.parse(await (window as any).semioWgpuIntrospection.dumpAccessibility());
    const candidates = projection.windows.flatMap((window: any) => window.nodes.filter((node: any) => node.role === "spinbutton" && node.key.endsWith(".row.beam-kvh-c24.curated.stepper")).map((node: any) => ({ window: window.windowId, key: node.key, value: node.valueNow })));
    const imported = candidates.filter((row: any) => row.value === expected);
    if (imported.length !== 1) return false;
    if (imported[0].window === windowId && imported[0].key === key) return { mode: "same-window", imported: imported[0] };
    const old = candidates.filter((row: any) => row.window === windowId && row.key === key && row.value === 0);
    return old.length === 1 ? { mode: "separate-window", source: old[0], imported: imported[0] } : false;
  }, { windowId: source.window, key: source.node.key, expected: original }, { timeout: 150_000 });
  const evidence = await restored.jsonValue(); await restored.dispose();
  assert.equal(await page.locator('[data-semio-os-error]').count(), 0);
  return { name, source: { window: source.window, key: source.node.key }, original, changed: 0, restored: original, publication: evidence, bytes: bytes.length };
}
