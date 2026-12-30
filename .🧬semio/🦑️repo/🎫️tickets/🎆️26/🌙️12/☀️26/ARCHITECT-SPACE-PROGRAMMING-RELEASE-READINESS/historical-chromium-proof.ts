import { launchAcceptanceBrowserV1 } from "./playwright-engine.ts";
import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { resolve, join } from "node:path";
import cases from "./pages-smoke.json" with { type: "json" };
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
const selectedLocale = process.env.HISTORICAL_LOCALE ?? "en-GB";
const selected = cases.find(row => row.locale === selectedLocale);
if (!selected) throw new Error(`Unknown historical locale ${selectedLocale}`);
const packed = process.argv[2] !== undefined;
const site = resolve(process.argv[2] ?? ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️26/ARCHITECT-SPACE-PROGRAMMING-RELEASE-READINESS/🗑️generated/poc-host/site-rel-baseline");
const staged = packed ? await serveStaticSite(site) : undefined;
const origin = staged?.origin ?? "http://127.0.0.1:6042";
const url = new URL("/?example=demo", origin).href;
const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
let browser, context, phase = "provenance";
try {
  const html = await (await fetch(url, { signal: AbortSignal.timeout(5000) })).text();
  const manifest = packed ? JSON.parse(await readFile(join(site, "semio-site.json"), "utf8")) : undefined;
  if (manifest && (!/^[a-f0-9]{12}$/.test(manifest.release) || !Array.isArray(manifest.entries) || !manifest.entries.length)) throw Error("Packed proof is missing its asset identity");
  const paths = manifest
    ? ["/r/" + manifest.release + "/semio-boot.js", ...manifest.entries]
    : [...html.matchAll(/(?:src|href)="\.\/(assets\/[^"]+)"/g)].map(match => match[1]);
  if (paths.length < 2) throw Error("HTML lacks expected static asset references");
  for (const path of paths) {
    const response = await fetch(new URL(path, url), { signal: AbortSignal.timeout(10_000) });
    if (!response.ok) throw Error("asset response " + response.status + " " + path);
    const served = new Uint8Array(await response.arrayBuffer()), local = await readFile(join(site, decodeURIComponent(new URL(path, url).pathname)));
    if (digest(served) !== digest(local)) throw Error("served asset differs from site on disk: " + path);
    console.log("asset verified", path, digest(served));
  }
  phase = "browser launch";
  browser = await launchAcceptanceBrowserV1();
  context = await browser.newContext({ locale: selected.locale, viewport: { width: 1440, height: 900 } });
  const page = await context.newPage(), errors: string[] = [], failures: string[] = [];
  page.on("pageerror", error => errors.push(error.message.slice(0, 400)));
  page.on("requestfailed", request => failures.push(`${phase} | ${request.resourceType()} | ${request.url()} | ${request.failure()?.errorText}`));
  page.on("response", response => { if (response.status() >= 400) failures.push(response.status() + " " + response.url()); });
  phase = "initial UI";
  await page.goto(url, { waitUntil: "domcontentloaded", timeout: 20_000 });
  if (packed) {
    const proof = page.locator(".architect-proof");
    const german = selected.locale.startsWith("de");
    await proof.getByText(german ? "Machbarkeitsnachweis" : "Proof of concept", { exact: true }).waitFor({ timeout: 5000 });
    const sample = await proof.getByRole("link", { name: german ? "Beispielprogramm öffnen" : "Open sample program" }).getAttribute("href");
    if (!sample || new URL(sample, url).href !== url) throw Error("Proof banner does not reach the sample program");
  }
  const shell = page.locator("[data-shell-id][data-shell-ready]").first();
  await shell.waitFor({ timeout: 60_000 });
  const register = shell.locator('[data-surface-window-kind-id="architect-register"]');
  const graph = shell.locator('[data-surface-window-kind-id="architect-graph"]').getByRole("application");
  const graphNode = (value: string) => graph.locator("[data-graph-outline-node]").getByRole("button", { name: new RegExp("^" + value + "(?:,|$)") });
  await Promise.all([register.getByRole("button", { name: "Reception", exact: true }).waitFor({ timeout: 40_000 }), graphNode("Reception").waitFor({ timeout: 40_000 })]);
  console.log("initial register and graph ready");
  const before = shell.getByText(`Reception ↔ Waiting [${cases[0]!.before}]`, { exact: true }).or(shell.getByText(`Waiting ↔ Reception [${cases[0]!.before}]`, { exact: true }));
  const oldPair = await before.innerText({ timeout: 20_000 });
  const pair = oldPair.replace(` [${cases[0]!.before}]`, "");
  phase = "relationship change";
  await before.click({ timeout: 15_000 });
  await shell.getByText(`${pair} [${cases[0]!.after}]`, { exact: true }).waitFor({ timeout: 20_000 });
  console.log(`relationship changed ${cases[0]!.before} to ${cases[0]!.after}`);
  phase = "room edit";
  const room = register.getByRole("button", { name: "Reception", exact: true });
  await room.focus();
  await room.press("F2");
  const textbox = register.locator('input').filter({ hasNot: page.locator('[type="hidden"]') }).first();
  await textbox.waitFor({ timeout: 10_000 });
  console.log("rename input", JSON.stringify({ value: await textbox.inputValue(), label: await textbox.getAttribute("aria-label") }));
  await textbox.fill(selected.renamedSpace);
  await textbox.press("Enter");
  const newPair = pair.replace("Reception", selected.renamedSpace);
  await Promise.all([
    register.getByRole("button", { name: selected.renamedSpace, exact: true }).waitFor({ timeout: 20_000 }),
    graphNode(selected.renamedSpace).waitFor({ timeout: 20_000 }),
    shell.getByText(`${newPair} [${cases[0]!.after}]`, { exact: true }).waitFor({ timeout: 20_000 }),
  ]);
  console.log("room edit reflected in register, relationship and graph");
  phase = "save";
  await shell.locator('[data-semio-browser-documents="saved"]').waitFor({ timeout: 20_000 });
  console.log("saved indicator observed");
  phase = "reload";
  await page.reload({ waitUntil: "domcontentloaded", timeout: 20_000 });
  await Promise.all([
    shell.locator('[data-semio-browser-documents="saved"]').waitFor({ timeout: 40_000 }),
    register.getByRole("button", { name: selected.renamedSpace, exact: true }).waitFor({ timeout: 40_000 }),
    graphNode(selected.renamedSpace).waitFor({ timeout: 40_000 }),
    shell.getByText(`${newPair} [${cases[0]!.after}]`, { exact: true }).waitFor({ timeout: 40_000 }),
  ]);
  console.log("reload persisted register, relationship and graph");
  console.log("network failures", JSON.stringify(failures));
  console.log("page errors", JSON.stringify(errors));
  if (errors.length || failures.length) throw Error("page or network errors occurred");
} catch (error) {
  console.error("historical smoke stopped at", phase, error instanceof Error ? error.message : String(error));
  process.exitCode = 1;
} finally {
  try { await context?.close(); await browser?.close(); }
  finally { staged?.server.closeAllConnections(); staged?.server.close(); }
}
