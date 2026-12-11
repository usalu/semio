import { strict as assert } from "node:assert";
import type { Page } from "playwright";
import { curatedStepper, type CuratedProjectionWindow } from "./wgpu-curated-address.ts";

type Hit = { controlId: string };

/** 🔀️ Verifies both real spawned owners after an archive import into a two-document Space. */
export async function spawnedArchiveSwitchAcceptance(page: Page) {
  const tree = async (): Promise<CuratedProjectionWindow[]> => (await page.evaluate(async () => JSON.parse(await (window as any).semioWgpuIntrospection.dumpAccessibility()))).windows;
  const value = async () => curatedStepper(await tree(), /^spawned$/iu, "beam-kvh-c24", "curated").node.valueNow;
  const target = async () => {
    const hits: Hit[] = (await page.evaluate(async () => JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()))).hits;
    const previous = hits.filter(hit => hit.controlId.startsWith("shell.spawned.previous::"));
    const next = hits.filter(hit => hit.controlId.startsWith("shell.spawned.next::"));
    assert.equal(previous.length, 1); assert.equal(next.length, 1);
    const old = previous[0]!.controlId.slice("shell.spawned.previous::".length);
    assert.ok(old && next[0]!.controlId.slice("shell.spawned.next::".length) === old, "Expected exactly two selectable live owners");
    return { id: old, control: previous[0]!.controlId };
  };
  const switchTo = async (control: string, expected: number) => {
    const node = page.locator('[data-semio-wgpu-accessibility] [data-node-key]').and(page.locator('[data-node-key=' + JSON.stringify(control) + ']'));
    await node.waitFor({ state: "attached", timeout: 30_000 }); assert.equal(await node.count(), 1); await node.press("Enter");
    await page.waitForFunction(async value => { const tree = JSON.parse(await (window as any).semioWgpuIntrospection.dumpAccessibility()); const rows = tree.windows.filter((window: any) => window.windowId === "spawned").flatMap((window: any) => window.nodes.filter((node: any) => node.role === "spinbutton" && node.key.endsWith(".row.beam-kvh-c24.curated.stepper"))); return rows.length === 1 && rows[0].valueNow === value; }, expected, { timeout: 60_000 });
  };
  const importedCount = Number(await value());
  assert.ok(Number.isSafeInteger(importedCount) && importedCount > 0);
  const source = await target();
  await switchTo(source.control, 0);
  await page.waitForFunction(async id => { const hits = JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()).hits; return hits.some((hit: Hit) => hit.controlId.startsWith("shell.spawned.previous::") && hit.controlId.slice("shell.spawned.previous::".length) !== id); }, source.id, { timeout: 30_000 });
  const imported = await target();
  assert.notEqual(source.id, imported.id);
  await switchTo(imported.control, importedCount);
  return { sourceOwner: source.id, importedOwner: imported.id, sourceCount: 0, importedCount };
}
