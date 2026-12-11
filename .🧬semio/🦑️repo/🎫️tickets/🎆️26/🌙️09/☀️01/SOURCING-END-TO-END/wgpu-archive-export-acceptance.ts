import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import type { Page } from "playwright";
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts";

type Hit = { controlId: string; rect: [number, number, number, number] };

/** 📦️ Exports the mounted document and verifies its authentic catalog member. */
export async function archiveExportAcceptance(page: Page) {
  const chrome = async () => page.evaluate(async () => JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()));
  const toggle = "framework.window.sourcingPool.engagement.toggle";
  await page.waitForFunction(async id => JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()).hits.some((hit: Hit) => hit.controlId === id), toggle, { timeout: 30_000 });
  const hits = (await chrome()).hits.filter((hit: Hit) => hit.controlId === toggle) as Hit[];
  assert.equal(hits.length, 1);
  const [x, y, width, height] = hits[0]!.rect;
  assert.ok(width > 0 && height > 0);
  await page.mouse.click(x + width / 2, y + height / 2);
  const action = page.locator('[data-semio-wgpu-accessibility] [data-node-key$="action.exportArtifactDocument"]');
  await action.waitFor({ state: "attached", timeout: 30_000 });
  assert.equal(await action.count(), 1);
  const cursor = (await chrome()).actions.at(-1)?.seq ?? 0;
  const pending = page.waitForEvent("download", { timeout: 120_000 });
  void pending.catch(() => undefined);
  await action.press("Enter");
  await page.waitForFunction(async cursor => JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()).actions.some((entry: any) => entry.seq > cursor && entry.action === "exportArtifactDocument"), cursor, { timeout: 30_000 });
  const download = await pending;
  assert.match(download.suggestedFilename(), /^curation-\d{8}T\d{6}Z\.semio-archive$/u);
  const path = await download.path();
  assert.ok(path, "Browser did not retain the download");
  const bytes = await readFile(path);
  const archive = decodeDocumentArchiveBytes(bytes);
  assert.ok(archive.parent_pack.length > 0);
  assert.deepEqual(Buffer.from(encodeDocumentArchiveBytes(archive)), bytes, "Archive must be canonical");
  assert.ok(archive.members.every((member, index) => member.ordinal === index && member.reference.artifact_id === member.owner.child_id && member.envelope_pack.length > 0));
  const catalog = archive.members.filter(member => member.owner.slot === "catalog");
  assert.equal(catalog.length, 1, "Expected the authentic catalog child");
  const member = catalog[0]!;
  assert.equal(member.reference.artifact_kind, "s.stdio.semio");
  assert.equal(member.reference.standard, "v1");
  assert.equal(member.reference.subset, "kit");
  assert.equal(member.owner.parent.artifact_kind, "s.sourcing.curation");
  if (await action.count() > 0) {
    const current = (await chrome()).hits.filter((hit: Hit) => hit.controlId === toggle) as Hit[];
    assert.equal(current.length, 1);
    const [left, top, w, h] = current[0]!.rect;
    assert.ok(w > 0 && h > 0);
    await page.mouse.click(left + w / 2, top + h / 2);
  }
  return { name: download.suggestedFilename(), bytes, evidence: { name: download.suggestedFilename(), bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex"), members: archive.members.length, catalog: { ordinal: member.ordinal, reference: member.reference, owner: member.owner, envelopeSha256: createHash("sha256").update(Buffer.from(member.envelope_pack)).digest("hex") } } };
}
