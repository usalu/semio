import type { Driver } from "./bim-editor-driver.ts";

type OutlineRow = Readonly<{ id: string }>;

/** 🎯️ Finds two distinct authored kinds in the displayed page. */
export function planOutlineTargetsV1(rows: readonly OutlineRow[], walls: readonly string[], openings: readonly string[]): { wall: number; opening: number } | null {
  const wallIds = new Set(walls), openingIds = new Set(openings), seen = new Set<string>();
  let wall = -1, opening = -1;
  for (const [index, row] of rows.entries()) {
    if (!row.id || seen.has(row.id) || (wallIds.has(row.id) && openingIds.has(row.id))) return null;
    seen.add(row.id);
    if (wall < 0 && wallIds.has(row.id)) wall = index;
    if (opening < 0 && openingIds.has(row.id)) opening = index;
  }
  return wall < 0 || opening < 0 ? null : { wall, opening };
}

/** 🎯 Verifies that keyboard focus returned to the drawing surface itself. */
export function hasDrawingSurfaceFocusV1(element: Element): boolean {
  return element.hasAttribute("data-drawing-surface") && element.ownerDocument.activeElement === element;
}

/** ♿️ Exercises the mounted mixed outline for two known authored kinds. */
export async function mixedOutlineAcceptanceV1(driver: Driver, window: "plan" | "section", name: string, firstIds: readonly string[], secondIds: readonly string[]): Promise<void> {
  await driver.show(window);
  const surface = driver.surface(window);
  const trigger = surface.getByRole("button", { name, exact: true });
  await trigger.waitFor({ state: "visible", timeout: 30000 });
  await trigger.focus();
  await driver.press("Enter");
  const list = surface.getByRole("listbox", { name, exact: true });
  await list.waitFor({ state: "visible", timeout: 30000 });
  if (!await list.evaluate((element: HTMLElement) => element.ownerDocument.activeElement === element)) throw new Error("Outline listbox did not receive keyboard focus");
  const options = list.getByRole("option");
  const rows: OutlineRow[] = await options.evaluateAll((elements: HTMLElement[]) => elements.map(element => ({ id: element.getAttribute("data-outline-target") ?? "" })));
  const targets = planOutlineTargetsV1(rows, firstIds, secondIds);
  if (!targets) throw new Error("Outline does not contain both distinct authored target kinds on its first page");
  const moveTo = async (index: number) => {
    await driver.press("Home");
    for (let at = 0; at < index; at++) await driver.press("ArrowDown");
    const id = await options.nth(index).getAttribute("id");
    if (!id || await list.getAttribute("aria-activedescendant") !== id) throw new Error("Arrow navigation did not reach the authored target");
  };
  const selected = async (index: number, value: string) => {
    const deadline = Date.now() + 30000;
    while (Date.now() < deadline) {
      if (await options.nth(index).getAttribute("aria-selected") === value) return;
      await driver.settle(200);
    }
    throw new Error("Outline selection did not reach the guest");
  };
  await moveTo(targets.wall);
  await driver.press("Enter");
  await selected(targets.wall, "true");
  if (!await surface.evaluate(hasDrawingSurfaceFocusV1)) throw new Error("Enter did not return focus to the owning drawing surface");
  await trigger.waitFor({ state: "visible", timeout: 30000 });
  await trigger.focus();
  await driver.press("Enter");
  await moveTo(targets.opening);
  await driver.press("Space");
  await selected(targets.opening, "true");
  await selected(targets.wall, "true");
  await driver.press("Enter");
  await selected(targets.opening, "true");
  await selected(targets.wall, "false");
  if (!await surface.evaluate(hasDrawingSurfaceFocusV1)) throw new Error("Enter did not return focus to the owning drawing surface");
  const total = Number(await options.first().getAttribute("aria-setsize"));
  if (!Number.isSafeInteger(total) || total < rows.length) throw new Error("Outline set size is invalid");
  if (total > rows.length) {
    await trigger.waitFor({ state: "visible", timeout: 30000 });
    await trigger.focus();
    await driver.press("Enter");
    const settlePage = async (wanted: (value: number) => boolean) => {
      const deadline = Date.now() + 30000;
      while (Date.now() < deadline) {
        const [ordinal, busy]=await Promise.all([options.first().getAttribute("aria-posinset"),list.getAttribute("aria-busy")]);
        if (wanted(Number(ordinal)) && busy !== "true") return;
        await driver.settle(200);
      }
      throw new Error("Outline page did not settle");
    };
    await driver.press("PageDown");
    await settlePage(value => value > 1);
    await driver.press("PageUp");
    await settlePage(value => value === 1);
    await selected(targets.opening, "true");
    await selected(targets.wall, "false");
  }
}

/** 🗺️ Verifies the Plan outline against the exported house. */
export async function planOutlineAcceptanceV1(driver: Driver): Promise<void> {
  const snapshot = JSON.parse((await driver.download("plan-outline-model.json", () => driver.action("plan", "exportModel", { format: "json" }))).toString("utf8"));
  if (!snapshot.walls || !snapshot.openings) throw new Error("Native model lacks wall or opening identities");
  await mixedOutlineAcceptanceV1(driver, "plan", driver.language === "de" ? "Grundrisselemente" : "Floor plan elements", Object.keys(snapshot.walls), Object.keys(snapshot.openings));
}
