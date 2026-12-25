import { node, panel, tryText, keys } from "./lib.mjs";
import { readFileSync, writeFileSync } from "node:fs";
export default async (page, log, out) => {
  const transfer = async row => {
    const art = await panel(page, "artifact");
    const item = node(page, `forms-play-document.transfer.${row}`);
    if (!(await item.isVisible())) await art.getByText("Actions", { exact: true }).first().click();
    await item.waitFor({ timeout: 30000 });
    return item;
  };
  const [chooser] = await Promise.all([page.waitForEvent("filechooser"), (await transfer("import")).click()]);
  await chooser.setFiles(out + "/workshop-backup.json");
  const apply = node(page, "forms-play-document.transfer.apply");
  await apply.waitFor({ timeout: 90000 }).catch(async () => { log("PANEL", (await page.locator("body").innerText()).replace(/\n+/g, " | ").slice(0, 2500)); await page.screenshot({ path: out + "/s9-fail.png" }); });
  await apply.click();
  await page.waitForTimeout(6000);
  log("IMPORTED", await tryText(page));
  const [file] = await Promise.all([page.waitForEvent("download", { timeout: 60000 }), (await transfer("export")).click()]);
  const text = readFileSync(await file.path(), "utf8");
  writeFileSync(out + "/workshop.forms", text);
  log(file.suggestedFilename(), text.length, text.slice(0, 300));
  await page.locator('[id="framework.panel.artifact"]').first().click();
  await page.locator('[id="playground.navbar.modes.responses"]').first().click();
  await page.waitForTimeout(10000);
  await page.screenshot({ path: out + "/s9-resp.png" });
  log("RESP", (await page.locator("body").innerText()).replace(/\n+/g, " | ").slice(0, 2000));
};
