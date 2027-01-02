import assert from "node:assert/strict";
import { inspectHover3d, Hover3dInconclusive } from "./hover-3d-observation.mjs";

export class Target3dInconclusive extends Error {
  constructor(message, evidence) { super(message); this.name = "Target3dInconclusive"; this.evidence = evidence; }
}

/** 📦 Physically select the target cage and resize it during the same solve. */
export async function inspectTarget3d(page, { startNest, startupTimeout = 90000, hover = inspectHover3d } = {}) {
  const evidence = { samples: [] };
  const stop = message => { throw new Target3dInconclusive(message, evidence); };
  try { evidence.hover = await hover(page, { startNest, startupTimeout }); }
  catch (error) {
    if (error instanceof Hover3dInconclusive) { evidence.hover = error.evidence; stop(error.message); }
    throw error;
  }
  if (evidence.hover.cage?.outcome !== "passed") stop("The physical target cage selection was inconclusive");
  const prefix = evidence.hover.run, id = "container:euro-pallet";
  assert.match(prefix, /^framework\.toolRun\.\d+$/);
  assert.equal(evidence.hover.cage.hover?.id, id);
  const button = name => page.getByRole("button", { name, exact: true });
  const status = page.locator(`[data-ui-node-key="${prefix}.status"]`);
  const running = async phase => {
    if (!await status.isVisible()) await button("Tool runs").click();
    const text = (await status.innerText()).trim();
    evidence.samples.push({ phase, text });
    if (/^(Complete|Finalizing|Finalized)\b/.test(text)) stop(`The run finished ${phase}`);
    assert.match(text, /^Running\b/, `The same run must be Running ${phase}`);
  };
  const host = page.locator(".semio-world-3d-host:visible").first();
  const selection = async phase => {
    const guest = JSON.parse(await host.getAttribute("data-guest-selection-json") || "{}");
    evidence.samples.push({ phase, selected: guest.selectedIds });
    assert.ok(guest.selectedIds?.includes(id), `Target identity lost ${phase}`);
  };
  await running("after physical target selection");
  await selection("before width edit");
  const width = page.locator('[data-ui-node-key="nest-nest3d-inspector.width.control"]').first();
  if (!await width.isVisible()) await button("Inspection").click();
  await width.waitFor({ state: "visible", timeout: startupTimeout });
  const original = Number(await width.inputValue());
  assert.equal(original, 1200, "The selected physical target must expose its authored width");
  const changed = original + 100;
  const row = page.getByRole("row").filter({ hasText: "Euro pallet 1200 x 800" });
  const shown = value => row.getByRole("cell", { name: new RegExp("^" + value + "\\s*×") });
  await shown(original).waitFor({ state: "visible", timeout: startupTimeout });
  const set = async value => {
    if (!await width.isVisible()) await button("Inspection").click();
    await width.fill(String(value)); await width.press("Tab");
    try { await shown(value).waitFor({ state: "visible", timeout: 5000 }); }
    catch (error) { await running("while waiting for width commit"); throw error; }
    assert.equal(Number(await width.inputValue()), value);
  };
  evidence.width = { before: original, changed };
  await set(changed);
  await selection("after width edit");
  await running("after width edit");
  await set(original);
  await selection("after width restore");
  await running("after width restore");
  evidence.width.restored = original;
  evidence.outcome = "passed";
  return evidence;
}
