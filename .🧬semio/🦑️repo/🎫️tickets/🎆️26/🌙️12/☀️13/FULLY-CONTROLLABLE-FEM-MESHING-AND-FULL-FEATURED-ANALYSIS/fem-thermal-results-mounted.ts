import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const [dimension, address, kind = "continuum"] = process.argv.slice(2);
if ((dimension !== "2d" && dimension !== "3d") || !address) throw Error("Pass 2d or 3d and a developer origin");
if (kind !== "continuum" && kind !== "member") throw Error("Choose continuum or member");
const url = new URL(address);
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1") throw Error("Use a local developer origin");
const expectedDigest = process.env.FEM_EXPECTED_DIGEST;
if (!expectedDigest || !/^[0-9a-f]{64}$/.test(expectedDigest)) throw Error("Provide the serving component digest");
const receipt = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
async function verifyReceipt() {
  const response = await fetch(receipt);
  if (!response.ok || (await response.json()).wasmSha256 !== expectedDigest) throw Error("Serving component receipt changed");
}
await verifyReceipt();
const matrix = join(resolve(import.meta.dir, "../../../../../../.."), ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const fixture = JSON.parse(readFileSync(join(import.meta.dir, "fem-thermal-load-lifecycle.json"), "utf8"));
const out = join(import.meta.dir, "🗑️generated", "thermal-results-" + dimension + "-" + url.port + (kind === "member" ? "-member" : ""));
mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS[dimension], url: url.href }, browser, { out, shots: join(out, "shots") });
const name = "Thermal Only Verification";
const caseRow = new RegExp("^" + name + "\\b");
const target = kind === "member" ? "elementId" : dimension === "2d" ? "regionId" : "solidId";
const host = fixture[dimension][target];
const observations: Record<string, unknown> = {};
let caseId = "";

async function command(verb: string, arguments_: Record<string, unknown>) {
  ctx.verbKinds = new Map([[verb, "command"]]);
  const result = await ctx.runAction(verb, arguments_, { win: "model" });
  if (!result.pass || !result.observed.includes("via command")) throw Error(result.observed);
}

async function source() {
  await ctx.panel("Results", true);
  const control = ctx.page.getByRole("combobox", { name: "Source", exact: true }).first();
  const choice = await ctx.chooseOption(control, new RegExp(name, "i"));
  if (!choice.ok) throw Error("Thermal case missing from Results Source " + JSON.stringify(choice.options));
  await ctx.panel("Results", false);
}

function settledCaption(caption: string) {
  return dimension === "2d" ? /^Converged\b/.test(caption) : caption === "Case: " + caseId;
}

async function frame(label: string, accept: (digest: string) => boolean, acceptCaption: (caption: string) => boolean = () => true) {
  const clip = APPS[dimension].resultsClip;
  await ctx.panel("Inspection", false);
  await ctx.page.mouse.move(8, 8);
  let frameDigest = "", caption = "", previous = "";
  let sameCount = 0;
  let bytes: Buffer | undefined;
  const elapsed = await ctx.until(async () => {
    caption = await ctx.caption();
    if (!settledCaption(caption) || !acceptCaption(caption)) {
      sameCount = 0;
      return false;
    }
    bytes = await ctx.screenshotBytes(clip);
    frameDigest = createHash("sha256").update(bytes).digest("hex");
    sameCount = previous === frameDigest ? sameCount + 1 : 0;
    previous = frameDigest;
    return sameCount >= 2 && accept(frameDigest);
  }, 90_000, 300);
  observations[label] = { caption, frameDigest, elapsed };
  if (bytes) writeFileSync(join(out, label + ".png"), bytes);
  if (elapsed < 0) throw Error("Results frame did not settle for " + label + " " + JSON.stringify(observations[label]));
  return frameDigest;
}

async function history(action: "Undo" | "Redo") {
  await ctx.panel("History", true);
  await ctx.historyPanel().getByRole("button", { name: action, exact: true }).first().click();
  await ctx.panel("History", false);
}

try {
  await ctx.init();
  await ctx.boot(90_000);
  await ctx.workbench();
  await command("addLoadCase", { name, selfWeight: false });
  const selected = await ctx.selectRow(caseRow, { group: "Load Cases" });
  if (!selected.ok || !selected.sel?.id) throw Error("Could not resolve the authored thermal-only case");
  caseId = selected.sel.id;
  const caseTreeRow = await ctx.findRow(caseRow);
  const caseSummary = (await caseTreeRow?.innerText()) ?? "";
  if (!/\b0 Loads\b/.test(caseSummary) || /Self Weight/.test(caseSummary)) throw Error("Expected an empty case without self-weight, received " + caseSummary);
  observations.caseSummary = caseSummary;
  await ctx.toSummary();
  await source();
  const emptyCaption = (caption: string) => dimension !== "2d" || /Residual\s+0(?:\.0+)?e[+-]?0\b/i.test(caption);
  const baseline = await frame("baseline", () => true, emptyCaption);
  await command("addThermalLoad", { [target]: host, caseId, deltaT: fixture.initial });
  const hot = await frame("heated", digest => digest !== baseline);
  await history("Undo");
  await frame("undo", digest => digest === baseline, emptyCaption);
  await history("Redo");
  await frame("redo", digest => digest === hot);
  await verifyReceipt();
  writeFileSync(join(out, "report.json"), JSON.stringify({ pass: true, dimension, kind, wasmSha256: expectedDigest, caseId, host, observations }, null, 2));
  console.log("PASS " + dimension + " thermal-only case updated the settled Results image and Undo/Redo restored both frames");
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ pass: false, dimension, kind, wasmSha256: expectedDigest, caseId, host, observations, error: String(error) }, null, 2));
  await ctx.shot("thermal-results-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
