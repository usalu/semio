import assert from "node:assert/strict";
import { verifyPreparedProgrammingPageV1 } from "./prepared-pages.ts";
import { launchAcceptanceBrowserV1 } from "./playwright-engine.ts";
import cases from "./pages-smoke.json" with { type: "json" };
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

const row = cases.find(candidate => candidate.locale === (process.env.HISTORICAL_LOCALE ?? "en-GB"));
assert.ok(row, "Select a workbench fixture locale.");
const root = await verifyPreparedProgrammingPageV1(process.argv[2]!, process.argv[3]!);
const site = await serveStaticSite(root);
try {
  const browser = await launchAcceptanceBrowserV1();
  try {
    const page = await browser.newPage({ locale: row.locale, viewport: { width: 1440, height: 900 } });
    page.on("pageerror", error => console.error("page error", error.message));
    page.on("console", event => {
      const text = event.text();
      if (event.type() === "error" || /^input #\d+ .* refused:/u.test(text)) console.error("console", text);
    });
    const entry = new URL(row.path, site.origin);
    entry.pathname = "/🌐️.html";
    const response = await page.goto(entry.href);
    assert.ok(response?.ok(), "The verified cohort HTML did not load.");
    const shell = page.locator('[data-shell-id][data-shell-ready]');
    await shell.waitFor({ timeout: 60_000 });
    const report = shell.locator('[data-surface-window-kind-id="architect-report"]');
    if (!(await report.isVisible())) {
      await page.keyboard.press("ControlOrMeta+p");
      await page.locator('[data-command-item-id="window.architect-report"]').click({ timeout: 12_000 });
    }
    await report.getByText(row.report.generate, { exact: true }).click({ timeout: 12_000 });
    console.log("The report pane opened its generator.");
    await report.getByText(row.report.example, { exact: true }).click({ timeout: 12_000 });
    const saved = report.locator('[role="treeitem"][id*="architect-report.saved."][aria-selected="true"]');
    await saved.waitFor({ timeout: 20_000 });
    await report.getByText(row.report.kind, { exact: true }).waitFor({ timeout: 20_000 });
    await report.getByText(row.report.overview, { exact: true }).waitFor({ timeout: 20_000 });
    console.log(row.locale, "report selected and previewed", await saved.getAttribute("id"));
  } finally { await browser.close(); }
} finally { site.server.closeAllConnections(); site.server.close(); }
