import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const load = (path: string) => import(pathToFileURL(resolve(process.cwd(), path)).href);
const { repoPlaywrightBrowsersPath } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts");
process.env.PLAYWRIGHT_BROWSERS_PATH = repoPlaywrightBrowsersPath(process.cwd());
const { browserLaunchOptionsV1, launchBrowserV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts");
const { clickCommandRow, unfoldActionsRail } = await load("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts");
const home = process.env.BIM_SMOKE_URL ?? "http://127.0.0.1:58310";
const output = join(import.meta.dirname, "🗑️generated", "import-probe");
const started = performance.now();
const say = (text: string) => console.log(`${Math.round(performance.now() - started)}ms ${text}`);
const browser = await launchBrowserV1(browserLaunchOptionsV1());
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 960 }, acceptDownloads: true, locale: "en-US" });
  page.on("console", message => {
    const text = message.text();
    if (text.startsWith("[probe]") || message.type() === "error" || /os-shell|switchToPluginApp|surface-switch|retirement/u.test(text)) say(`console.${message.type()} ${text.slice(0, 1500)}`);
  });
  const describe = (request: { method(): string; url(): string; postDataBuffer(): Buffer | null }) => {
    const url = new URL(request.url());
    if (url.pathname !== "/semio-backbone") return undefined;
    const folder = (url.searchParams.get("uri") ?? "").split("/os").slice(1).join("/os");
    return `${request.method()} os${folder} ${url.searchParams.get("documentId")} ${request.method() === "PUT" ? `${request.postDataBuffer()?.length} bytes` : ""}`;
  };
  page.on("request", request => { const line = describe(request); if (line) say(line); });
  page.on("requestfailed", request => { const line = describe(request); if (line) say(`FAILED ${request.failure()?.errorText} ${line}`); });
  const instrument = async (suffix: string, edits: readonly (readonly [string, string])[]) => {
    await page.route((url: URL) => decodeURIComponent(url.pathname).endsWith(suffix), async route => {
      const response = await route.fetch();
      let body = await response.text();
      for (const [site, replacement] of edits) {
        if (body.split(site).length !== 2) say(`PROBE MISS ${suffix} ${site}`);
        else body = body.replace(site, () => replacement);
      }
      await route.fulfill({ response, body });
    });
  };
  const trace = "new Error().stack.split('\\n').slice(2,7).map(l=>decodeURIComponent(l.trim()).replace(/\\(?http[^ ]*ShellHost\\//,'').replace(/\\(?http[^ ]*framework\\//,'')).join(' < ')";
  await instrument("/🗄️shell-uri-documents/🔸️open-document/🟦️.ts", [
    ["const documentTarget = resolveDocumentOpeningTarget(", `console.log("[probe] open", ref.documentId, JSON.stringify(bindings?.map(b=>b.path??b.kind)), target?.session?.instanceId, ${trace}); const documentTarget = resolveDocumentOpeningTarget(`],
  ]);
  await instrument("/🗄️shell-uri-documents/🟠️close-document/🟦️.ts", [
    ["autoPersistedRef.current.add(key);", `console.log("[probe] autosave", key, JSON.stringify(decision), JSON.stringify([...attached]), syncBackboneUri); autoPersistedRef.current.add(key);`],
    ["entry.creationMount?.close(", `console.log("[probe] close", runtimeKey, entry.session.instanceId, ${trace}); entry.creationMount?.close(`],
  ]);
  const transfer = async (verb: string) => {
    await unfoldActionsRail(page);
    const action = page.locator(`[data-slot="window-action-pane"] [id="action.${verb}"]:visible`).first();
    if (await action.isVisible()) await action.click({ timeout: 20000 });
    else await clickCommandRow(page, verb);
  };
  const editor = page.locator('button[data-app-id="s.bim.model@1/*#editor"][data-role="editor"][aria-pressed="true"]');
  const name = page.locator('input[data-ui-node-key="bim-properties.name.input"]');
  const showName = async () => {
    if (!(await name.isVisible())) {
      const properties = page.getByText("Properties", { exact: true });
      if (!(await properties.isVisible())) await page.getByText("Inspection", { exact: true }).click({ timeout: 20000 });
      await name.waitFor({ timeout: 2000 }).catch(() => undefined);
      if (!(await name.isVisible())) await properties.click({ timeout: 20000 });
    }
    await name.waitFor({ timeout: 20000 });
  };
  const boot = async (label: string) => {
    say(`--- ${label}`);
    await page.goto(`${home}/?example=demo`, { waitUntil: "domcontentloaded", timeout: 120000 });
    await editor.waitFor({ timeout: 180000 });
    await page.locator(`[data-surface-id^="window:"][data-surface-id$='"bim-edit-schedule"]']`).first().waitFor({ timeout: 180000 });
    await page.waitForTimeout(4000);
    for (let attempt = 1; ; attempt++) {
      try { await showName(); return; }
      catch (error) { if (attempt === 4) throw error; }
    }
  };
  const watch = async (label: string, seconds: number) => {
    for (let second = 0; second < seconds; second += 3) {
      await showName().catch(() => undefined);
      say(`${label} name=${await name.inputValue().catch(() => "?")} notices=${await page.locator("[data-notice-code]").evaluateAll(nodes => nodes.map(node => node.getAttribute("data-notice-code")).join(","))}`);
      await page.waitForTimeout(3000);
    }
  };
  await boot("first boot");
  await watch("first", 6);
  await name.fill("Demo Audit 42");
  await name.blur();
  await watch("edited", 9);
  const [download] = await Promise.all([page.waitForEvent("download", { timeout: 150000 }), transfer("exportArtifactDocument")]);
  const archivePath = join(output, "probe.semio-archive");
  await download.saveAs(archivePath);
  if (process.env.BIM_PROBE_FRESH_DEVICE === "1") await page.evaluate(() => localStorage.clear());
  await boot("second boot");
  await watch("reloaded", 9);
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 60000 }), transfer("importArtifactDocument")]);
  say("--- import");
  await chooser.setFiles(archivePath);
  await watch("imported", 24);
  await boot("third boot");
  await watch("after import reload", 12);
} finally {
  await browser.close();
}
