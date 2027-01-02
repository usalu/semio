import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chooseBim, openWith } from "./bim-acceptance-gaps.ts";
import type { Driver } from "./bim-editor-driver.ts";
import { exactOutlinePagesAcceptanceV1 } from "./bim-outline-exact-pages.ts";
import { hasDrawingSurfaceFocusV1 } from "./bim-plan-outline-acceptance.ts";
import { watchSectionPointerV1 } from "./bim-section-outline-acceptance.ts";
import { buildSectionPaginationIfcV1 } from "./bim-section-pagination-ifc.ts";
import { expectedSectionPaginationIdsV1, readSectionPaginationSnapshotV1, requireSectionPaginationCutV1 } from "./bim-section-pagination-model.ts";

const filename = "section-pagination.ifc";
const depth = 1;

async function keepFixture(path: string, text: string): Promise<void> {
  try {
    await writeFile(path, text, { flag: "wx" });
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    if (await readFile(path, "utf8") !== text) throw new Error("Existing Section pagination fixture has different bytes");
  }
}

async function selectFirstOutlineRow(driver: Driver, name: string, target: string): Promise<void> {
  const section = driver.surface("section");
  const trigger = section.getByRole("button", { name, exact: true });
  await trigger.waitFor({ state: "visible", timeout: 30_000 });
  await trigger.focus();
  await driver.press("Enter");
  const list = section.getByRole("listbox", { name, exact: true });
  await list.waitFor({ state: "visible", timeout: 30_000 });
  await driver.press("Home");
  const row = list.getByRole("option").first();
  const id = await row.getAttribute("id");
  if (!id || await row.getAttribute("data-outline-target") !== target || await list.getAttribute("aria-activedescendant") !== id) {
    throw new Error("Section home did not reach the first independently verified Outline target");
  }
  await driver.press("Space");
  const selected = list.getByRole("option", { selected: true });
  await selected.first().waitFor({ state: "visible", timeout: 30_000 });
  if (await selected.count() !== 1 || await selected.first().getAttribute("data-outline-target") !== target) {
    throw new Error("Section did not preserve the exact selected target before pagination");
  }
}

/** 🏗️ Exercises IFC import, typed Section creation, selection and exact multi-page navigation in the real mounted editor. */
export async function sectionPaginationMountedAcceptanceV1(driver: Driver): Promise<Readonly<{ view: string; targets: number }>> {
  const fixture = buildSectionPaginationIfcV1();
  const path = join(driver.out, filename);
  await keepFixture(path, fixture.ifc);
  await driver.boot();

  const dialog = openWith(driver);
  const opened = driver.page.locator('[data-notice-code="shell.documentTransfer.file-opened"], [data-notice-code="shell.documentTransfer.file-opened-converted"]')
    .filter({ hasText: filename }).first();
  await driver.chooseFile(path, () => driver.command("openArtifactFile"));
  await dialog.waitFor({ state: "visible", timeout: 30_000 });
  await chooseBim(driver, dialog);
  await dialog.waitFor({ state: "hidden", timeout: 30_000 });
  await opened.waitFor({ state: "visible", timeout: 120_000 });
  await driver.show("plan");

  const before = await readSectionPaginationSnapshotV1(driver, "section-pagination-before.json");
  const expected = expectedSectionPaginationIdsV1(before, fixture.products, fixture.pageSize);
  await driver.focus("plan");
  if (!await driver.surface("plan").evaluate(hasDrawingSurfaceFocusV1)) throw new Error("Plan did not regain keyboard focus after native export");
  const stopGuard = await watchSectionPointerV1(driver.page);
  let view: string;
  try {
    const announcement = driver.frame("plan").locator('[data-slot="window-tool-announcement"]').first();
    const idleText = (await announcement.innerText()).trim();
    await driver.arm("Shift+E");
    const armedText = (await announcement.innerText()).trim();
    if (!armedText || armedText === idleText) throw new Error("Section drawing tool did not acquire the plan keyboard");
    for (const [x, y] of [fixture.marker.start, fixture.marker.end, [fixture.marker.end[0], fixture.marker.end[1] + depth]]) {
      await driver.enter(`${x}m; ${y}m`, "plan");
    }
    await driver.idle();
    const after = await readSectionPaginationSnapshotV1(driver, "section-pagination-cut.json");
    view = requireSectionPaginationCutV1(before, after, { ...fixture.marker, depth }, expected.storey);
    expectedSectionPaginationIdsV1(after, fixture.products, fixture.pageSize);
    await driver.show("section");
    const name = driver.language === "de" ? "Schnitt" : "Section";
    const first = expected.orderedIds[0]!;
    await selectFirstOutlineRow(driver, name, first);
    await exactOutlinePagesAcceptanceV1(driver, "section", name, {
      orderedIds: expected.orderedIds, pageSize: fixture.pageSize, selectedIds: new Set([first]),
    });
  } finally {
    await stopGuard();
  }

  await driver.show("plan");
  await driver.idle();
  const end = await readSectionPaginationSnapshotV1(driver, "section-pagination-after.json");
  if (requireSectionPaginationCutV1(before, end, { ...fixture.marker, depth }, expected.storey) !== view) {
    throw new Error("Section identity changed during Outline pagination");
  }
  expectedSectionPaginationIdsV1(end, fixture.products, fixture.pageSize);
  return Object.freeze({ view, targets: expected.orderedIds.length });
}
