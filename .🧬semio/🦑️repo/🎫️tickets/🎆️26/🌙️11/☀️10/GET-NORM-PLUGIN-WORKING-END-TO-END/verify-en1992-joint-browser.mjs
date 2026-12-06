import { strict as assert } from "node:assert";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { jointProbeFailureV1 } from "./joint-probe-evidence.mjs";

const ticket = fileURLToPath(new URL(".", import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const require = createRequire(join(root, "🏢️semio-tech", "🎡️play", "package.json"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = require("playwright");
const { expect } = require("@playwright/test");
const timeout = 240_000;
const origin = process.env.PLAYWRIGHT_BASE_URL;
assert(origin, "The replay must provide its admitted Play origin");

const browser = await chromium.launch({ args: ["--in-process-gpu", "--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 1000 } });
const faults = [], requests = [];
const evidence = { stage: "shell", geometry: {}, action: {} };
const componentPath = value => { try { const url = new URL(value); return url.origin === new URL(origin).origin && decodeURIComponent(url.pathname).startsWith("/🔌️plugin-modules/") ? decodeURIComponent(url.pathname) : undefined; } catch { return undefined; } };
page.on("requestfailed", request => { const path = componentPath(request.url()); if (path) requests.push(`${path}: ${request.failure()?.errorText ?? "unknown"}`); });
page.on("response", response => { const path = componentPath(response.url()); if (path && response.status() >= 400) requests.push(`${path}: HTTP ${response.status()}`); });
page.on("pageerror", error => faults.push(error.message));
page.on("console", message => {
  if (/semantic failure|input #\d+ .*refused|plugin\.internal\.zero-progress/.test(message.text())) {
    faults.push(message.text().split("\n")[0]);
  }
});

try {
  await page.goto(new URL("#en1992", origin).href, { waitUntil: "commit" });
  const shell = page.locator('[data-shell-id="en1992"]');
  await expect(shell).toHaveAttribute("data-shell-ready", "en1992", { timeout });
  const skip = shell.locator('[id="ui.introduction.skip"]');
  if (await skip.isVisible()) await skip.click({ timeout });
  const ledgerSequence = async () => {
    const issued = await page.evaluate(() => globalThis.__semioInputLedger?.issued);
    assert(Number.isSafeInteger(issued), "The Vite development input ledger must be available");
    return issued;
  };
  const requireAppliedAction = async (after, action, windowId) => {
    const result = await page.waitForFunction(({ after, action, windowId }) => {
      const match = globalThis.__semioInputLedger?.recent?.find(entry =>
        entry.inputSeq > after && entry.action === action &&
        (windowId === undefined || entry.windowId === windowId) && entry.outcome);
      return match?.outcome;
    }, { after, action, windowId }, { timeout: 20_000 });
    const outcome = await result.jsonValue();
    evidence.action[action] = outcome;
    assert.equal(outcome.kind, "applied", JSON.stringify(outcome));
  };
  const model = shell.locator('[data-ui-node-key="norm.en1992.play.viewport"] .semio-world-3d-host').first();
  const geometry = async () => model.evaluate(host => {
    const canvas = host.querySelector("canvas[data-world-geometry-drawn]");
    const meshes = JSON.parse(host.getAttribute("data-meshes-json") ?? "{}");
    const instances = JSON.parse(host.getAttribute("data-instances-json") ?? "{}");
    return { revision: host.dataset.worldGeometryRevision, drawn: canvas?.dataset.worldGeometryRevision,
      vertices: Number(canvas?.dataset.worldGeometryVertices ?? 0), meshes: Object.keys(meshes).length, instances: Object.keys(instances).length };
  });
  const waitGeometry = async previous => {
    await expect.poll(async () => {
      try {
        const value = await geometry();
        return Boolean(value.revision && value.revision === value.drawn && value.vertices > 0 && value.meshes > 0 && value.instances > 0 && (!previous || value.revision !== previous));
      } catch { return false; }
    }, { timeout }).toBe(true);
    return geometry();
  };
  evidence.stage = "fixture-baseline";
  const openingGeometry = await waitGeometry();
  evidence.geometry.opening = openingGeometry;
  evidence.stage = "activate-failing-fixture";
  const beforeFixture = await ledgerSequence();
  await shell.locator('[id="playground.navbar.fixture"]').click({ timeout });
  await page.getByRole("option", { name: "Failing Under-Reinforced", exact: true }).click({ timeout });
  await requireAppliedAction(beforeFixture, "setActiveExample");
  evidence.stage = "geometry-after-fixture";
  evidence.geometry.fixture = await waitGeometry(openingGeometry.revision);
  const anchor = shell.getByText(/^anc-1 ·/).first();
  await expect(anchor).toBeVisible({ timeout });
  evidence.stage = "expand-anchor";
  await anchor.click({ timeout });
  const outliner = shell.locator('[data-ui-node-key="norm-outliner-tree"]').first();
  const select = outliner.getByText("Select", { exact: true }).filter({ visible: true });
  await expect(select).toHaveCount(1, { timeout: 20_000 });
  await expect(select).toBeVisible({ timeout: 20_000 });
  evidence.stage = "select-anchor";
  const beforeSelection = await ledgerSequence();
  await select.click({ timeout: 20_000 });
  await requireAppliedAction(beforeSelection, "setSelectedCheckId", "norm-en1992-outliner");
  evidence.stage = "open-inspection";
  const inspectionNavigation = page.getByText("Inspection", { exact: true }).filter({ visible: true });
  await expect(inspectionNavigation).toHaveCount(1, { timeout: 20_000 });
  await inspectionNavigation.click({ timeout: 20_000 });

  evidence.stage = "inspection-selection";
  const panel = page.locator('[data-ui-node-key="norm-inspection"]').first();
  await expect.poll(async () => {
    const text = await panel.innerText({ timeout: 2000 }).catch(() => "");
    assert(!text.includes("Selected check not available"), "The inspection reports the selected check as unavailable: " + text.slice(0, 200));
    return text.includes("en1992-4.interaction.anc-1");
  }, { timeout: 20_000 }).toBe(true);
  evidence.stage = "check-identity";
  const checkId = page.getByText("en1992-4.interaction.anc-1", { exact: true }).filter({ visible: true });
  await expect(checkId).toHaveCount(1, { timeout: 20_000 });
  const inspection = checkId.locator('xpath=ancestor::*[.//*[normalize-space(.)="Status"] and .//*[normalize-space(.)="Utilization"]][1]');
  await expect(inspection.getByText("Tension–shear interaction", { exact: true })).toBeVisible({ timeout: 20_000 });
  const row = key => inspection.getByText({ status: "Status", utilization: "Utilization" }[key], { exact: true }).locator('xpath=ancestor::*[@role="treeitem"][1]');
  const initialGeometry = await waitGeometry();
  evidence.geometry.initial = initialGeometry;
  const status = row("status");
  const utilization = row("utilization");
  const percentage = async () => {
    const text = await utilization.innerText({ timeout: 5000 });
    const number = text.match(/([\d.,]+)\s*%/)?.[1];
    assert(number, text);
    return Number(number.replaceAll(",", ""));
  };

  await expect(status).toContainText(/Fail/, { timeout });
  const before = await percentage();
  evidence.action.before = before;
  assert(before > 100, "The fixture must start over its interaction limit");
  const remedy = inspection.getByText(/Apply — .*anchor anc-1.*written together/).first();
  evidence.stage = "apply-remedy";
  const beforeRemedy = await ledgerSequence();
  await remedy.click({ timeout });
  await requireAppliedAction(beforeRemedy, "applyRemedy");
  await expect.poll(percentage, { timeout }).toBeLessThanOrEqual(100);
  const after = await percentage();
  evidence.action.after = after;
  await expect(status).toContainText(/\b(?:Pass|Warning|Unverified basis)\b/, { timeout });
  const afterStatus = await status.innerText();
  evidence.action.afterStatus = afterStatus;
  evidence.stage = "geometry-after-apply";
  const afterGeometry = await waitGeometry(initialGeometry.revision);
  evidence.geometry.after = afterGeometry;
  await status.click({ timeout });
  evidence.stage = "undo-remedy";
  await page.keyboard.press("ControlOrMeta+z");
  await expect(status).toContainText(/Fail/, { timeout });
  await expect.poll(percentage, { timeout }).toBe(before);
  evidence.action.undo = await percentage();
  evidence.stage = "geometry-after-undo";
  const undoGeometry = await waitGeometry(afterGeometry.revision);
  evidence.geometry.undo = undoGeometry;
  assert.deepEqual(faults, []);
  assert.deepEqual(requests, []);
  console.log(JSON.stringify({ check: "en1992-4.interaction.anc-1", before, after, afterStatus, undo: await percentage(), geometry: { initial: initialGeometry, after: afterGeometry, undo: undoGeometry } }));
} catch (error) {
  await page.screenshot({ path: join(ticket, "🗑️generated", "en1992-joint-browser-failure.png") }).catch(() => {});
  const body = await page.locator("body").innerText({timeout:2000}).catch(() => "");
  const scopes = {};
  for (const [name, selector] of Object.entries({ outliner: '[data-ui-node-key="norm-outliner-tree"]', checks: '[data-tree-window-key="norm-checks.list"]', inspection: '[data-ui-node-key="norm-inspection"]' })) {
    scopes[name] = (await page.locator(selector).first().innerText({timeout:1500}).catch(() => "")).slice(0, 4000);
  }
  evidence.geometry.current = await page.locator('[data-ui-node-key="norm.en1992.play.viewport"] .semio-world-3d-host').first().evaluate(host => {
    const canvas = host.querySelector("canvas[data-world-geometry-drawn]");
    return { revision: host.dataset.worldGeometryRevision, drawn: canvas?.dataset.worldGeometryRevision, vertices: canvas?.dataset.worldGeometryVertices };
  }).catch(() => null);
  const controls = await page.evaluate(() => Array.from(document.querySelectorAll('button, a, [role], input, select, [tabindex]')).filter(element => {
    const rect = element.getBoundingClientRect(), style = getComputedStyle(element);
    return rect.width > 0 && rect.height > 0 && style.visibility !== "hidden" && style.display !== "none";
  }).slice(0, 250).map(element => ({ tag: element.tagName, role: element.getAttribute("role"), text: (element.innerText || element.getAttribute("aria-label") || "").trim().slice(0, 160), html: element.outerHTML.slice(0, 500) }))).catch(() => []);
  const labels = await page.evaluate(() => Array.from(document.querySelectorAll("body *")).filter(element => ["Inspection", "Id", "Status", "Utilization", "en1992-4.interaction.anc-1"].includes(element.textContent?.trim()) && element.children.length === 0 && element.getBoundingClientRect().width > 0).slice(0, 30).map(element => element.parentElement?.outerHTML.slice(0, 1200))).catch(() => []);
  const inputLedger = await page.evaluate(() => { try { return JSON.parse(JSON.stringify(globalThis.__semioInputLedger?.recent ?? [])).slice(-20); } catch (error) { return { error: String(error) }; } }).catch(() => []);
  console.error(JSON.stringify({ ...jointProbeFailureV1({ faults, requests, error, url:page.url(), body }), scopes, evidence, controls, labels, inputLedger }));
  process.exitCode = 1;
} finally {
  await browser.close();
}
