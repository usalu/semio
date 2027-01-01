import type { Driver } from "./bim-editor-driver.ts";
import { mixedOutlineAcceptanceV1 } from "./bim-plan-outline-acceptance.ts";
import { pagesWindowSurface } from "./site/window-surface.mjs";

/** ♿️ Checks the mounted Section outline with authored wall and column identities. */
export async function sectionOutlineAcceptanceV1(driver: Driver): Promise<void> {
  const snapshot = JSON.parse((await driver.download("section-outline-model.json", () => driver.action("plan", "exportModel", { format: "json" }))).toString("utf8"));
  if (!snapshot.walls || !snapshot.columns || !Object.keys(snapshot.walls).length || !Object.keys(snapshot.columns).length) throw new Error("Native model lacks wall or column identities");
  await mixedOutlineAcceptanceV1(driver, "section", driver.language === "de" ? "Schnitt" : "Section", Object.keys(snapshot.walls), Object.keys(snapshot.columns));
}

/** 🖱️ Detects pointer input over the mounted Section surface until the returned guard is released. */
export async function watchSectionPointerV1(page: Driver["page"]): Promise<() => Promise<void>> {
  const key = "__bimSectionOutlinePointerGuard";
  await page.evaluate(({ name, selector }: { name: string; selector: string }) => {
    const state = { touched: false, listen: (event: Event) => {
      if (event.composedPath().some(node => node instanceof Element && node.matches(selector))) state.touched = true;
    } };
    (window as any)[name] = state;
    for (const type of ["pointermove", "pointerdown", "pointerup"]) document.addEventListener(type, state.listen, true);
  }, { name: key, selector: pagesWindowSurface("bim-edit-section") });
  return async () => {
    const touched = await page.evaluate((name: string) => {
      const state = (window as any)[name];
      if (!state) throw new Error("Section pointer guard disappeared");
      for (const type of ["pointermove", "pointerdown", "pointerup"]) document.removeEventListener(type, state.listen, true);
      delete (window as any)[name];
      return state.touched as boolean;
    }, key);
    if (touched) throw new Error("Section received pointer input before its cold outline completed");
  };
}
