import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { visibleSolidFace } from "./fem3d-viewport-face-hit.ts";

const [address] = process.argv.slice(2);
if (!address) throw Error("Pass an isolated 3D candidate URL");
const url = new URL(address);
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1" || Number(url.port) < 6130) throw Error("Use an isolated candidate containing the face support form");
const receiptUrl = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
const receipt = async () => {
  const response = await fetch(receiptUrl);
  if (!response.ok) throw Error("Could not read the component receipt");
  const { wasmSha256 } = await response.json() as { wasmSha256?: string };
  if (!wasmSha256 || !/^[0-9a-f]{64}$/.test(wasmSha256)) throw Error("Invalid component digest");
  return wasmSha256;
};
const wasmSha256 = await receipt();
const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const fixture = JSON.parse(readFileSync(join(root, "✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit/face-support-dialog.json"), "utf8"));
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const canvasPick = process.argv.includes("--canvas");
const out = join(import.meta.dir, "🗑️generated", (canvasPick ? "3d-viewport-face-" : "3d-face-support-") + url.port);
mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS["3d"], url: url.href }, browser, { out, shots: join(out, "shots") });
const steps: string[] = [];
const springLabel = "Spring kz (N/m per m²)";

try {
  await ctx.init();
  await ctx.boot(90_000);
  const solid = await ctx.selectRow(/^sol1(?: |$)/, { group: "Solids" });
  if (!solid.ok) throw Error(solid.why ?? "Could not select sol1");
  let ordinal = fixture.face;
  let caption: string;
  if (canvasPick) {
    await ctx.inspTree().getByRole("treeitem", { name: "Focus", exact: true }).click();
    if (await ctx.util(/^Select Faces\b/) < 0) throw Error("Select Faces could not be activated");
    const surface = ctx.page.locator('.semio-world-3d-host[data-surface-id*="fem3d.play.model"]').first();
    await surface.locator("canvas").waitFor({ state: "visible" });
    const expected = await visibleSolidFace(surface, fixture.solidId);
    ordinal = expected.ordinal;
    await ctx.page.mouse.click(expected.x, expected.y);
    if (await ctx.until(async () => {
      const state = JSON.parse((await surface.getAttribute("data-guest-selection-json")) ?? "{}");
      return state.selectedIds?.includes(expected.target);
    }, 15_000, 100) < 0) throw Error("The guest did not select the authored face predicted by the ray: " + expected.target);
    caption = (await ctx.inspTree().locator('[id*="face.boundary"]').first().innerText()).trim();
    await ctx.inspTree().getByRole("treeitem", { name: "Add Face Support", exact: true }).click();
    steps.push("Model ray selected the exact authored face " + expected.target);
  } else {
    await ctx.page.locator('[id*="' + fixture.picker + '"]').first().click();
    const face = ctx.page.locator('[id*="' + fixture.picker + '.option.' + ordinal + '"]').first();
    caption = (await face.innerText()).trim();
    if (!/Outline · Face 2/i.test(caption)) throw Error("The authored face label disagrees: " + caption);
    await face.click();
  }
  const support = new RegExp("^sup-[^ ]+ · " + fixture.solidId + " #" + ordinal + " · Tx Ty · k", "i");
  const dialog = ctx.page.getByRole("dialog").filter({ hasText: "Add Face Support" }).first();
  await dialog.getByRole("textbox", { name: "Fixed Degrees of Freedom", exact: true }).fill(fixture.fixed);
  await dialog.getByRole("spinbutton", { name: springLabel, exact: true }).fill(String(fixture.springTz));
  await dialog.getByRole("button", { name: "Add Support", exact: true }).click();
  await dialog.waitFor({ state: "hidden" });
  const selected = await ctx.selectRow(support, { group: "Supports" });
  if (!selected.ok) throw Error(selected.why ?? "Could not see the support on face " + ordinal);
  const field = await ctx.field("Face", ["support.face-index"]);
  if (!field || !caption.includes((await ctx.readField(field)).trim())) throw Error("The inspector shows a different face");
  const spring = await ctx.field(springLabel, ["support.spring-tz"]);
  if (!spring || Number(await ctx.readField(spring)) !== fixture.springTz) throw Error("The inspector did not preserve the distributed spring");
  const edit = await ctx.editField(support, springLabel, { keys: ["support.spring-tz"], group: "Supports", value: fixture.springTz + 1_000_000 });
  if (!edit.pass) throw Error(edit.observed);
  const edited = await ctx.selectRow(support, { group: "Supports" });
  if (!edited.ok) throw Error("The edited support could not be selected");
  await ctx.btn("Delete").last().click({ timeout: 8000 });
  await ctx.panel("Artifact", true);
  await ctx.expandGroup("Supports");
  if (await ctx.until(async () => !(await ctx.artTree().getByText(support).count()), 15_000, 120) < 0) throw Error("The support remained after Delete");
  await ctx.panel("History", true);
  await ctx.historyPanel().getByRole("button", { name: "Undo", exact: true }).first().click();
  await ctx.panel("Artifact", true);
  await ctx.expandGroup("Supports");
  if (!await ctx.findRow(support)) throw Error("Undo did not restore the support");
  steps.push(caption + " support created, edited, deleted, and restored");
  if (await receipt() !== wasmSha256) throw Error("The browser candidate changed during the test");
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: true, wasmSha256, steps }, null, 2));
  console.log("PASS " + steps.join(" → "));
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: false, wasmSha256, error: String(error), steps, console: ctx.consoleSince(0) }, null, 2));
  await ctx.shot("face-support-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
