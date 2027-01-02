import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chooseBim, openWith } from "./bim-acceptance-gaps.ts";
import type { Driver } from "./bim-editor-driver.ts";

/** 📥 Opens the exact IFC in the mounted editor and reads its native model export. */
export async function readMountedIfcModelV1(driver: Driver, filename: string, source: string): Promise<unknown> {
  const path = join(driver.out, filename);
  try { await writeFile(path, source, { flag: "wx" }); }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "EEXIST" || await readFile(path, "utf8") !== source) throw error;
  }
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
  const download = await driver.download(filename.replace(/\.ifc$/i, "-native.json"), () => driver.action("plan", "exportModel", { format: "json" }));
  return JSON.parse(download.toString("utf8"));
}
