import { node, panel, tryText, keys } from "./lib.mjs";
export default async (page, log, out) => {
  await panel(page, "inspection");
  const art = await panel(page, "artifact");
  await art.getByText("Hexagonal Column", { exact: false }).first().click();
  await page.waitForTimeout(4000);
  await page.screenshot({ path: out + "/s8-sel.png" });
  await node(page, "forms-play-inspector.question.required").waitFor({ timeout: 60000 }).catch(() => log("no required row"));
  const required = node(page, "forms-play-inspector.question.required");
  log("found", await required.count(), JSON.stringify(await keys(page, "forms-play-inspector.question")).slice(0, 300));
  if (await required.count()) log(await required.evaluate(e => e.outerHTML.slice(0, 600)));
  await node(page, "forms-play-inspector.question.required").locator("input, [role=switch], [role=checkbox], button").first().click().catch(e => log(String(e).slice(0, 300)));
  await page.waitForTimeout(2500);
  await page.screenshot({ path: out + "/s8.png" });
  await page.locator('[id="framework.panel.inspection"]').first().click();
  for (let step = 0; step < 4; step++) {
    log("PAGE", step, await tryText(page));
    await page.screenshot({ path: out + `/s8-${step}.png` });
    if (!(await node(page, "forms-try.next").count())) break;
    await node(page, "forms-try.next").click();
    await page.waitForTimeout(3000);
  }
  if (await node(page, "forms-try.submit").count()) { await node(page, "forms-try.submit").click(); await page.waitForTimeout(8000); }
  log("AFTER", await tryText(page), JSON.stringify(await keys(page, "forms-try.")).slice(0, 700));
  await page.screenshot({ path: out + "/s8-after.png" });
  const download = node(page, "forms-try.answers.download");
  if (await download.count()) {
    const [file] = await Promise.all([page.waitForEvent("download", { timeout: 30000 }).catch(() => null), download.click()]);
    log("answer file", file ? file.suggestedFilename() : "none");
    if (file) log((await import("node:fs")).readFileSync(await file.path(), "utf8").slice(0, 600));
  }
  await page.locator('[id="playground.navbar.modes.responses"]').first().click();
  await page.waitForTimeout(6000);
  log("RESP", (await page.locator("body").innerText()).replace(/\n+/g, " | ").slice(0, 1500));
  await page.screenshot({ path: out + "/s8-resp.png" });
};
