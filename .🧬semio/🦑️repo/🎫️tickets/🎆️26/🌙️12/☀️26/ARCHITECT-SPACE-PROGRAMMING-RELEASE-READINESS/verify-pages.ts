import assert from "node:assert/strict";
import { csvFormatRows, csvParseRows } from "d3-dsv";
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { type Browser, type Locator, type Page, type Request } from "playwright";
import { requireWorkbookReport, requireWorkbookSpaceName } from "./verify-workbook.ts";
import { createAmbiguousIdentityWorkbook, createRegisterWorkbook, requireWorkbookRefusalV1 } from "./workbook-import.ts";
import { createUncachedFormulaWorkbook } from "./formula-workbook.ts";
import { launchAcceptanceBrowserV1 } from "./playwright-engine.ts";
import { documentNavigationV1 } from "./document-navigation.ts";
import cases from "./pages-smoke.json" with { type: "json" };

async function downloadFile(page: Page, action: Locator, extension: RegExp): Promise<Buffer> {
  const [download] = await Promise.all([
    page.waitForEvent("download", { timeout: 30_000 }),
    action.click({ timeout: 30_000 }),
  ]);
  try {
    assert.match(download.suggestedFilename(), extension);
    const stream = await download.createReadStream();
    assert.ok(stream, "The download has no readable content.");
    const bytes: Buffer[] = [];
    for await (const chunk of stream) bytes.push(chunk);
    return Buffer.concat(bytes);
  } finally {
    await download.delete();
  }
}

const escapeRegex = (value: string) => value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

function observePackedPage(page: Page, origin: string, bootPath: string, failures: string[], exampleTrace?: string[]) {
  let loadedPackedBootstrap = false;
  let offlineProbe = false;
  let expectedWorkbookRefusal: ((text: string) => boolean) | undefined;
  const bootFault = Promise.withResolvers<Error>();
  page.on("pageerror", error => {
    failures.push(error.message);
    bootFault.resolve(error);
  });
  page.on("console", message => {
    const text = message.text();
    if (offlineProbe && text === "Failed to load resource: net::ERR_INTERNET_DISCONNECTED") return;
    if (expectedWorkbookRefusal?.(text)) return;
    if (exampleTrace && message.type() === "debug" && /^\[example-publication\] (?:route-published|route-duplicate|route-typed-document|route-plain-document|example-command-plain-document|sink-entered|sink-invalid-origin-or-purpose|sink-choice-admitted)$/u.test(text) && exampleTrace.length < 24) exampleTrace.push(text);
    if (message.type() === "error" || /^input #\d+ .* refused: /.test(text)) failures.push(text);
    if (message.type() === "error") bootFault.resolve(new Error(text));
  });
  page.on("response", response => {
    const url = new URL(response.url());
    if (url.origin !== origin) return;
    if (url.pathname === bootPath && response.ok()) loadedPackedBootstrap = true;
    if (response.status() >= 400) failures.push(`${response.status()} ${url.pathname}`);
  });
  page.on("requestfailed", request => {
    const error = request.failure()?.errorText;
    if (offlineProbe && error === "net::ERR_INTERNET_DISCONNECTED") return;
    if (!page.isClosed() && new URL(request.url()).origin === origin) failures.push(`${error} ${request.url()}`);
  });
  return {
    setOfflineProbe(value: boolean) { offlineProbe = value; },
    async withWorkbookRefusal(detail: string, attempt: (observe: Promise<void>) => Promise<void>) {
      const code = "architect.import-invalid";
        const undeclared = `undeclared refusal ${code}: ${detail}`;
      expectedWorkbookRefusal = text =>
        text === undeclared || text === undeclared + " []" || text === undeclared + " Array(0)" ||
        (/^input #\d+ .* refused: /.test(text) && text.endsWith(` — ${code}: ${detail}`));
      const settled = page.locator(
        '[data-semio-transient-notice][role="alert"][data-notice-code="architect.import-invalid"], ' +
        '[data-semio-transient-notice][role="alert"][data-notice-code="shell.documentTransfer.action-file-failed"]',
      ).filter({ hasText: detail }).first().waitFor({ timeout: 30_000 });
      try {
        await this.awaitReady(attempt(settled));
      } finally {
        expectedWorkbookRefusal = undefined;
      }
    },
    get bootstrapped() { return loadedPackedBootstrap; },
    resetBootstrap() { loadedPackedBootstrap = false; },
    awaitReady<T>(ready: Promise<T>) {
      return Promise.race([ready, bootFault.promise.then(error => { throw error; })]);
    },
  };
}

async function runValidation(panel: Locator, { validationPrompt, validationAction, validationFindings, validationClear }: typeof cases[number]["workbench"]): Promise<void> {
  await panel.getByText(validationPrompt, { exact: true }).waitFor({ timeout: 30_000 });
  await panel.getByText(validationAction, { exact: true }).click({ timeout: 30_000 });
  const count = new RegExp(`^${escapeRegex(validationFindings)}[1-9]\\d*$`);
  await panel.getByText(count).or(panel.getByText(validationClear, { exact: true })).waitFor({ timeout: 30_000 });
}

/** 📱️ Edits the Space name through a touch focus change and checks the resulting adjacency label. */
async function verifyTouchRegister(shell: Locator, row: typeof cases[number]): Promise<void> {
  const selectSurface = async (id: string) => {
    await shell.locator(`[data-slot="mode-dock-tab"][data-window-id="${id}"] [role="tab"]`).tap({ timeout: 15_000 });
    return shell.locator(`[data-surface-window-kind-id="${id}"]`);
  };
  const [left, right] = row.spaces;
  const register = await selectSurface("architect-register");
  const grid = register.getByRole("grid", { name: row.register, exact: true });
  const name = (position: number, label: string) => grid.getByRole("textbox", {
    name: `${row.spaceNameLabelPrefix}${position} · ${label}`, exact: true,
  });
  const field = name(1, left);
  await field.tap({ timeout: 15_000 });
  await field.fill(row.renamedSpace);
  await name(2, right).tap({ timeout: 15_000 });
  const renamed = name(1, row.renamedSpace);
  await renamed.waitFor({ timeout: 30_000 });
  assert.equal(await renamed.inputValue(), row.renamedSpace);

  const adjacency = await selectSurface("architect-adjacency");
  await adjacency.getByText(`${row.renamedSpace} ↔ ${right} [${row.before}]`, { exact: true })
    .or(adjacency.getByText(`${right} ↔ ${row.renamedSpace} [${row.before}]`, { exact: true }))
    .waitFor({ timeout: 30_000 });
}

async function verifyResponsive(browser: Browser, origin: string, bootPath: string, row: typeof cases[number], phone: boolean): Promise<void> {
  const viewport = phone ? { width: 375, height: 812 } : { width: 768, height: 1024 };
  const context = await browser.newContext({ locale: row.locale, viewport, ...(phone ? { hasTouch: true } : {}) });
  const failures: string[] = [];
  try {
    const page = await context.newPage();
    const observation = observePackedPage(page, origin, bootPath, failures);
    await page.goto(origin + row.path);
    const shell = page.locator("[data-shell-id][data-shell-ready]");
    await observation.awaitReady(shell.waitFor({ timeout: 120_000 }));
    assert.ok(observation.bootstrapped, "Responsive view did not load the verified release bootstrap.");
    const toggle = shell.getByRole("button", { name: "Panel", exact: true }).and(shell.locator('button[id="ui.mobilePanel.toggle"]'));
    let content: Locator;
    if (phone) {
      await toggle.waitFor({ state: "visible", timeout: 30_000 });
      if (await toggle.getAttribute("aria-pressed") === "true") {
        await toggle.press("Enter");
        await shell.locator('[data-panel="mobilePanel"]').waitFor({ state: "hidden", timeout: 10_000 });
      }
      await toggle.press("Enter");
      try {
        await shell.locator('button[id="ui.mobilePanel.toggle"][aria-pressed="true"]').waitFor({ timeout: 10_000 });
        await shell.locator('[data-panel="mobilePanel"]').waitFor({ state: "visible", timeout: 10_000 });
      } catch (error) { throw new Error("mobile-panel-did-not-open", { cause: error }); }
      const mobilePanel = shell.locator('[data-panel="mobilePanel"]');
      await mobilePanel.locator('button[data-tab-id="architect-checks"]').click({ timeout: 30_000 });
      content = mobilePanel.locator('[data-slot="mobile-panel-content"]');
      assert.ok(await shell.locator('[inert] [data-surface-window-kind-id="architect-graph"], [inert] [role="grid"]').count(), "The editor must be inert while the mobile panel is open.");
    } else {
      assert.equal(await toggle.isVisible(), false, "The tablet must use the regular dock, not the mobile toggle.");
      await shell.locator('button[data-tab-id="architect-checks"]').click({ timeout: 30_000 });
      content = shell.locator('[data-slot="panel"][data-anchor="top-right"]');
    }
    await runValidation(content, row.workbench);
    if (phone) {
      await toggle.press("Enter");
      await shell.locator('[data-panel="mobilePanel"]').waitFor({ state: "hidden", timeout: 10_000 });
      await shell.locator('button[id="ui.mobilePanel.toggle"][aria-pressed="false"]').waitFor({ timeout: 10_000 });
      await shell.locator('[data-surface-window-kind-id="architect-graph"] canvas:visible, [role="grid"]:visible').first().waitFor({ state: "visible", timeout: 30_000 });
      assert.equal(await shell.locator('[inert] [data-surface-window-kind-id="architect-graph"], [inert] [role="grid"]').count(), 0, "The editor must leave the inert state when the mobile panel closes.");
      if (production) {
        await observation.awaitReady(verifyTouchRegister(shell, row));
        const menu = row.mobileMenu;
        await shell.getByRole("button", { name: menu.open, exact: true }).tap({ timeout: 15_000 });
        await page.getByRole("menuitem", { name: menu.window, exact: true }).tap({ timeout: 15_000 });
        await page.getByRole("menuitem", { name: menu.trace, exact: true }).tap({ timeout: 15_000 });
        await observation.awaitReady(shell.locator('[data-surface-window-kind-id="architect-trace"]').waitFor({ timeout: 30_000 }));
        const widths = await page.evaluate(() => [innerWidth, document.documentElement.scrollWidth]);
        assert.equal(widths[1], widths[0], "Opening Trace must preserve the viewport width.");
      }
    }
    assert.deepEqual(failures, [], `${row.locale} ${viewport.width}×${viewport.height}`);
    console.log(`${row.locale} | Architect ${phone ? "phone" : "tablet"} smoke passed`);
  } finally { await context.close(); }
}

/** 🌐️ Exercises the explicit first-run language choice and its saved reload. */
async function verifyFirstLanguage(browser: Browser, origin: string, bootPath: string): Promise<void> {
  const target = cases.find(row => row.locale.startsWith("de"));
  assert.ok(target, "Expected the German Architect acceptance case.");
  const context = await browser.newContext({ locale: "fr-CH", viewport: { width: 1440, height: 900 } });
  const failures: string[] = [];
  try {
    const page = await context.newPage();
    const observation = observePackedPage(page, origin, bootPath, failures);
    await page.goto(origin + target.path);
    const choice = page.getByRole("radiogroup", { name: "Language · Sprache", exact: true });
    await observation.awaitReady(choice.waitFor({ timeout: 30_000 }));
    assert.ok(observation.bootstrapped, "Language choice did not load the verified release bootstrap.");
    assert.equal(await choice.getByRole("radio", { checked: true }).count(), 0, "The chooser selected a language before user input.");
    const shell = page.locator("[data-shell-id][data-shell-ready]");
    assert.equal(await page.locator("[data-shell-id]").count(), 0, "The app mounted before the user chose a language.");
    const german = choice.getByRole("radio", { name: "Deutsch", exact: true });
    assert.equal(await german.getAttribute("lang"), "de");
    assert.equal(await choice.getByRole("radio", { name: "English", exact: true }).getAttribute("lang"), "en");
    await german.press("Space", { timeout: 15_000 });
    const [left, right] = target.spaces;
    const relationship = shell.getByText(`${left} ↔ ${right} [${target.before}]`, { exact: true })
      .or(shell.getByText(`${right} ↔ ${left} [${target.before}]`, { exact: true }));
    await observation.awaitReady(relationship.waitFor({ timeout: 120_000 }));
    assert.equal(await page.locator("html").getAttribute("lang"), "de");
    await page.reload();
    await observation.awaitReady(relationship.waitFor({ timeout: 120_000 }));
    assert.equal(await choice.count(), 0, "The saved language was lost on reload.");
    assert.equal(await page.locator("html").getAttribute("lang"), "de");
    assert.deepEqual(failures, [], "First-run language choice reported a browser error.");
    console.log("fr-CH | Architect explicitly selected and restored Deutsch");
  } finally { await context.close(); }
}

/** 🪟️ Exercises same-document read access and exact writer handoff between browser tabs. */
async function verifyWriterHandoff(browser: Browser, origin: string, bootPath: string): Promise<void> {
  const row = cases[0]!;
  const context = await browser.newContext({ locale: row.locale, viewport: { width: 1440, height: 900 } });
  try {
    const first = await context.newPage();
    const second = await context.newPage();
    const failures: string[] = [];
    const followerFailures: string[] = [];
    const initial = observePackedPage(first, origin, bootPath, failures);
    const follower = observePackedPage(second, origin, bootPath, followerFailures);
    const shell = (page: Page) => page.locator("[data-shell-id][data-shell-ready]");
    const grid = (page: Page) => shell(page).getByRole("grid", { name: row.register, exact: true });
    const name = (page: Page, value: string) => grid(page).getByRole("textbox", {
      name: new RegExp("^" + escapeRegex(row.spaceNameLabelPrefix) + "[1-9]\\d* · " + escapeRegex(value) + "$"),
    });
    const saved = (page: Page) => shell(page).locator('[data-semio-browser-documents="saved"]');
    const rename = async (page: Page, before: string, after: string) => {
      await name(page, before).fill(after, { timeout: 30_000 });
      await page.keyboard.press("Tab");
      await name(page, after).waitFor({ timeout: 30_000 });
      await saved(page).waitFor({ timeout: 30_000 });
    };
    const [left, right] = row.spaces;
    await first.goto(origin + row.path);
    await initial.awaitReady(name(first, left).waitFor({ timeout: 120_000 }));
    assert.ok(initial.bootstrapped, "Writer did not load the verified release bootstrap.");
    await initial.awaitReady(rename(first, left, row.renamedSpace));
    const documentId = await documentNavigationV1(first, shell(first)).active();
    const writer = await first.evaluate(async id => (await navigator.locks.query()).held?.find(lock =>
      lock.mode === "exclusive" && lock.name?.startsWith("semio-browser-documents:") && lock.name.endsWith("\n" + id)), documentId);
    assert.ok(writer?.name && writer.clientId, "The saved document has no exclusive browser writer.");

    await second.goto(origin + row.path);
    const relationship = (space: string) => shell(second).getByText(space + " ↔ " + right + " [" + row.before + "]", { exact: true })
      .or(shell(second).getByText(right + " ↔ " + space + " [" + row.before + "]", { exact: true }));
    await follower.awaitReady(relationship(row.renamedSpace).waitFor({ timeout: 120_000 }));
    assert.ok(follower.bootstrapped, "Following tab did not load the verified release bootstrap.");
    assert.equal(await documentNavigationV1(second, shell(second)).active(), documentId, "The following tab activated a different document.");
    const pending = await follower.awaitReady(second.waitForFunction(async held =>
      (await navigator.locks.query()).pending?.find(lock => lock.name === held.name && lock.mode === "exclusive" && lock.clientId !== held.clientId),
    writer, { timeout: 30_000 }));
    const next = await pending.jsonValue();
    await pending.dispose();
    assert.ok(next?.clientId, "No distinct following writer was queued.");
    assert.ok(await first.evaluate(async expected => (await navigator.locks.query()).held?.some(lock =>
      lock.name === expected.name && lock.clientId === expected.clientId), writer), "The first writer lost custody before close.");
    assert.deepEqual(failures, [], "The first writer reported a browser error.");

    await first.close();
    await follower.awaitReady(second.waitForFunction(async expected => (await navigator.locks.query()).held?.some(lock =>
      lock.name === expected.name && lock.clientId === expected.clientId), next, { timeout: 30_000 }));
    await follower.awaitReady(rename(second, row.renamedSpace, row.workbench.importedName));
    await second.reload();
    await follower.awaitReady(relationship(row.workbench.importedName).waitFor({ timeout: 120_000 }));
    await saved(second).waitFor({ timeout: 30_000 });
    assert.equal(await documentNavigationV1(second, shell(second)).active(), documentId, "Writer handoff changed the kept document identity.");
    assert.deepEqual(followerFailures, [], "The following writer reported a browser error.");
    console.log("Architect browser writer handed off and reopened the same saved document");
  } finally { await context.close(); }
}

const folderProof = process.env.SEMIO_PROGRAMMING_GATE === "local-folder-proof";
const liveProof = folderProof || process.env.SEMIO_PROGRAMMING_GATE === "live-proof";
const proof = liveProof || process.env.SEMIO_PROGRAMMING_GATE === "proof";
const production = process.env.SEMIO_PROGRAMMING_GATE === "production";
const target = process.argv[2];
assert.ok(target, "An Architect Pages checkout or an explicit local preview address is required.");

async function openTarget(value: string) {
  if (liveProof) {
    const url = new URL(value);
    assert.ok(url.protocol === "http:" && ["localhost", "127.0.0.1", "[::1]"].includes(url.hostname) &&
      url.pathname === "/" && !url.search && !url.hash && !url.username && !url.password,
    "The live proof accepts a loopback origin.");
    return { origin: url.origin, bootPath: "/@vite/client", close() {} };
  }
  assert.ok(existsSync(join(value, "index.html")), "The Pages checkout has no published index.html.");
  const manifestPath = join(value, "semio-site.json");
  assert.ok(existsSync(manifestPath), "The Pages directory has no packed release manifest.");
  const { release } = JSON.parse(await readFile(manifestPath, "utf8"));
  assert.ok(typeof release === "string" && /^[a-f0-9]{12}$/.test(release), "The Pages directory has no valid release identifier.");
  const bootPath = `/r/${release}/semio-boot.js`;
  assert.ok(existsSync(join(value, "r", release, "semio-boot.js")), "The packed Pages bootstrap is missing.");
  const host = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
  const { serveStaticSite } = await import(pathToFileURL(host).href);
  const { server, origin } = await serveStaticSite(value);
  return { origin, bootPath, close() { server.closeAllConnections(); server.close(); } };
}

const { origin, bootPath, close } = await openTarget(target);
const bootstrap = liveProof ? "the local Vite bootstrap" : "the verified release bootstrap";
try {
  const browser = await launchAcceptanceBrowserV1();
  try {
    for (const row of folderProof ? cases.slice(0, 1) : cases) {
      const context = await browser.newContext({ locale: row.locale, viewport: { width: 1440, height: 900 } });
      const failures: string[] = [];
      const elapsed: Record<string, number> = {};
      const exampleTrace: string[] = [];
      try {
        const page = await context.newPage();
        const observation = observePackedPage(page, origin, bootPath, failures, exampleTrace);
        const startupFontRequests: string[] = [];
        const recordStartupFont = (request: Request) => {
          const url = new URL(request.url());
          if (url.origin === origin && url.pathname.endsWith("guestslim-typst-fonts.bin")) startupFontRequests.push(url.pathname);
        };
        if (production) context.on("request", recordStartupFont);
        let phaseStarted = performance.now();
        const measure = (phase: string) => {
          const now = performance.now();
          elapsed[phase] = Math.round(now - phaseStarted);
          phaseStarted = now;
        };
        await page.goto(origin + (folderProof ? "/?example=demo" : row.path));
        const [left, right] = row.spaces;
        const pairLabels = [`${left} ↔ ${right}`, `${right} ↔ ${left}`];
        const shell = page.locator(liveProof && !folderProof
          ? '[data-shell-id="architect"][data-shell-ready]'
          : '[data-shell-id][data-shell-ready]');
        const before = pairLabels.map(pair => shell.getByText(`${pair} [${row.before}]`, { exact: true }));
        const editable = before[0].or(before[1]);
        const visibleLabel = await observation.awaitReady(editable.innerText({ timeout: 120_000 }));
        assert.ok(observation.bootstrapped, `Architect did not load ${bootstrap}.`);
        const pair = pairLabels.find(label => visibleLabel === `${label} [${row.before}]`);
        assert.ok(pair, visibleLabel);
        const report = shell.locator('[data-surface-window-kind-id="architect-report"]');
        const openReport = async () => {
          if (!(await report.isVisible())) {
            await page.keyboard.press("ControlOrMeta+p");
            await page.locator('[data-command-item-id="window.architect-report"]').click({ timeout: 15_000 });
          }
          await observation.awaitReady(report.getByText(row.report.generate, { exact: true }).waitFor({ timeout: 30_000 }));
        };
        const graph = shell.locator('[data-surface-window-kind-id="architect-graph"]').getByRole("application");
        const graphNode = (value: string) => graph.locator("[data-graph-outline-node]").getByRole("button", {
          name: new RegExp(`^${escapeRegex(value)}(?: · [\\p{N}\\p{Zs}.,]+m²)?(?:,|$)`, "u"),
        });
        const verifyGraphGrowth = async (addSpace: () => Promise<void>) => {
          const graphRows = graph.locator("[data-graph-outline-node]");
          const graphCanvas = graph.locator('canvas[data-graph-presentation="presented"]').first();
          await graphCanvas.waitFor({ timeout: 30_000 });
          const initialGraphRows = await graphRows.count();
          assert.ok(initialGraphRows > 0, "The program has no graph nodes.");
          const graphUpdate = await graphCanvas.evaluateHandle(canvas => {
            const marker = "data-graph-presentation";
            let invalidated = false;
            const observer = new MutationObserver(changes => {
              invalidated ||= changes.some(change => change.oldValue === "presented");
            });
            observer.observe(canvas, { attributeFilter: [marker], attributeOldValue: true });
            return {
              ready: () => invalidated && canvas.isConnected && canvas.getAttribute(marker) === "presented",
              stop: () => observer.disconnect(),
            };
          });
          try {
            await addSpace();
            await observation.awaitReady(graphRows.nth(initialGraphRows).waitFor({ timeout: 30_000 }));
            assert.equal(await graphRows.count(), initialGraphRows + 1, "Adding a space must add exactly one graph node.");
            await observation.awaitReady(page.waitForFunction(update => update.ready(), graphUpdate, { timeout: 30_000 }));
          } finally {
            await graphUpdate.evaluate(update => update.stop());
            await graphUpdate.dispose();
          }
        };
        if (!liveProof) await graph.locator('canvas[data-graph-presentation="presented"]').first().waitFor({ timeout: 30_000 });
        await graphNode(left).waitFor({ timeout: 30_000 });
        measure("ready");
        if (!liveProof) {
          const timing = await page.evaluate(() => performance.getEntriesByType("resource")
            .reduce((total, resource) => {
              const entry = resource as PerformanceResourceTiming;
              const url = new URL(entry.name);
              if (url.origin !== location.origin) return total;
              total.count++;
              total.transferBytes += entry.transferSize;
              if (/\.core\d*\.wasm\.gz\.bin$/u.test(url.pathname)) total.directCoreBytes += entry.encodedBodySize;
              if (/\/semio-parts\/[a-f0-9]{64}\.gzpart$/u.test(url.pathname)) total.packedPartBytes += entry.encodedBodySize;
              return total;
            }, { count: 0, transferBytes: 0, directCoreBytes: 0, packedPartBytes: 0 }));
          console.log(`${row.locale} | Architect graph ready | ${elapsed.ready} ms | ${JSON.stringify(timing)}`);
        }
        if (production) {
          context.off("request", recordStartupFont);
          assert.deepEqual(startupFontRequests, [], "Architect startup requested the shared Typst font pack.");
          const areas = shell.locator('[data-surface-window-kind-id="architect-areas"]');
          const chart = areas.getByRole("group", { name: row.areaChart.name, exact: true });
          await observation.awaitReady(chart.locator("canvas").first().waitFor({ timeout: 30_000 }));
          await chart.focus();
          const description = await chart.evaluate(element => {
            const document = element.ownerDocument;
            if (document.activeElement !== element) return "";
            return (element.getAttribute("aria-describedby") ?? "").split(/\s+/)
              .map(id => document.getElementById(id)?.textContent?.trim() ?? "").join(" ");
          });
          assert.ok(description.endsWith(row.areaChart.total), `Unexpected Area chart description: ${description}`);
          measure("area preview");
        }
        const edited = shell.getByText(`${pair} [${row.after}]`, { exact: true });
        await editable.click({ timeout: 30_000 });
        await edited.waitFor({ timeout: 30_000 });
        if (production) {
          await edited.press("ControlOrMeta+z");
          await observation.awaitReady(editable.waitFor({ timeout: 15_000 }));
          await editable.press("ControlOrMeta+Shift+z");
          await observation.awaitReady(edited.waitFor({ timeout: 15_000 }));
          measure("adjacency history");
          const pairWindow = shell.locator('[data-surface-window-kind-id="architect-adjacency"]');
          const chooseAdjacency = async (current: string, next: string) => {
            await pairWindow.getByRole("combobox", { name: `${pair} [${current}]`, exact: true }).click({ timeout: 15_000 });
            await page.getByRole("option", { name: next, exact: true }).click({ timeout: 15_000 });
            await observation.awaitReady(pairWindow.getByText(`${pair} [${next}]`, { exact: true }).waitFor({ timeout: 15_000 }));
          };
          await chooseAdjacency(row.after, row.explicitAdjacency);
          await chooseAdjacency(row.explicitAdjacency, row.after);
          measure("adjacency choice");
        }
        const grid = shell.getByRole("grid", { name: row.register, exact: true });
        const cell = grid.getByRole("gridcell").filter({ has: page.locator(`input[value=${JSON.stringify(left)}]`) });
        const nameLabel = (value: string) => new RegExp(
          `^${escapeRegex(row.spaceNameLabelPrefix)}[1-9]\\d* · ${escapeRegex(value)}$`,
        );
        const name = cell.getByRole("textbox", { name: nameLabel(left) });
        await name.click({ timeout: 30_000 });
        await cell.and(page.locator("[aria-selected=true]")).waitFor({ timeout: 30_000 });
        const renamedPair = pair === pairLabels[0] ? `${row.renamedSpace} ↔ ${right}` : `${right} ↔ ${row.renamedSpace}`;
        const saved = shell.locator(folderProof
          ? '[data-semio-local-document-id][data-semio-local-persisted="true"][aria-current="true"]'
          : '[data-semio-browser-documents="saved"]');
        if (production) {
          observation.setOfflineProbe(true);
          await context.setOffline(true);
        }
        try {
          if (production) assert.equal(await page.evaluate(() => navigator.onLine), false);
          await name.fill(row.renamedSpace);
          await page.keyboard.press("Tab");
          await shell.getByText(`${renamedPair} [${row.after}]`, { exact: true }).waitFor({ timeout: 30_000 });
          await grid.getByRole("textbox", { name: nameLabel(row.renamedSpace) }).waitFor({ timeout: 30_000 });
          await graphNode(row.renamedSpace).and(page.locator('[aria-pressed="true"]')).waitFor({ timeout: 30_000 });
          if (production) await observation.awaitReady(saved.waitFor({ timeout: 30_000 }));
        } finally {
          if (production) {
            await context.setOffline(false);
            observation.setOfflineProbe(false);
          }
        }
        measure(production ? "offline edit" : "edit");
        const verifyReload = async (space: string, label: string, phasePrefix = "") => {
          await saved.waitFor({ timeout: 30_000 });
          measure(`${phasePrefix}save`);
          observation.resetBootstrap();
          if (folderProof) await page.goto(origin + "/");
          else await page.reload();
          await observation.awaitReady(Promise.all([
            saved.waitFor({ timeout: 30_000 }),
            grid.getByRole("textbox", { name: nameLabel(space) }).waitFor({ timeout: 30_000 }),
            graphNode(space).waitFor({ timeout: 30_000 }),
            shell.getByText(`${label} [${row.after}]`, { exact: true }).waitFor({ timeout: 30_000 }),
          ]));
          assert.ok(observation.bootstrapped, `Architect did not reload ${bootstrap}.`);
          measure(`${phasePrefix}reload`);
        };
        if (production) await verifyReload(row.renamedSpace, renamedPair, "offline ");
        if (proof) {
          await verifyReload(row.renamedSpace, renamedPair);
          if (!liveProof) {
            const catalogue = shell.locator('[data-slot="panel"][data-anchor="top-left"]');
            const register = shell.locator('[data-surface-window-kind-id="architect-register"]');
            const german = row.locale.startsWith("de");
            const openCatalogue = () => shell.locator('button[data-tab-id="framework.panel.catalogue"]').click({ timeout: 30_000 });
            const focusAdjacency = () => shell.getByText(`${renamedPair} [${row.after}]`, { exact: true }).click({ timeout: 30_000 });
            await focusAdjacency();
            await openCatalogue();
            await catalogue.getByRole("treeitem").filter({ hasText: german ? /^Beteiligter$/ : /^stakeholder$/ }).click({ timeout: 30_000 });
            await register.getByRole("grid", { name: german ? "Beteiligter" : "stakeholder", exact: true }).or(
              register.getByText(german ? "Dieses Register ist leer." : "This register is empty.", { exact: true }),
            ).waitFor({ timeout: 30_000 });
            await register.getByRole("button", { name: german ? "Eintrag hinzufügen" : "Add item", exact: true }).click({ timeout: 30_000 });
            const newName = german ? "Neuer Eintrag" : "New item";
            await register.locator(`input[value=${JSON.stringify(newName)}]`).waitFor({ timeout: 30_000 });
            await catalogue.locator('[id$="architect-catalogue.register.elements"]').click({ timeout: 30_000 });
            await grid.getByRole("textbox", { name: nameLabel(row.renamedSpace) }).waitFor({ timeout: 30_000 });
            await openReport();
            const savedReports = report.locator('[role="treeitem"][id*="architect-report.saved."]');
            const existing = new Set(await savedReports.evaluateAll(rows => rows.map(row => row.id)));
            const changedPair = shell.getByText(new RegExp(`^${escapeRegex(renamedPair)} \\[`));
            await changedPair.click({ timeout: 30_000 });
            await catalogue.getByText(german ? "Kurzbericht erstellen" : "Generate summary report", { exact: true }).click({ timeout: 30_000 });
            await observation.awaitReady(savedReports.nth(existing.size).waitFor({ timeout: 30_000 }));
            const added = (await savedReports.evaluateAll(rows => rows.map(row => row.id))).filter(id => !existing.has(id));
            assert.equal(added.length, 1, "The catalogue must add one saved report.");
            await report.locator(`[id=${JSON.stringify(added[0])}]`).click({ timeout: 30_000 });
            await observation.awaitReady(report.getByText(row.report.kind, { exact: true }).waitFor({ timeout: 30_000 }));
            await verifyGraphGrowth(() => catalogue.getByText(german ? "Raum hinzufügen" : "Add space", { exact: true }).click({ timeout: 30_000 }));
            measure("cross-window actions and graph growth");
          }
          assert.deepEqual(failures, [], row.locale);
          console.log(`${row.locale} | Architect ${liveProof ? "local " : ""}proof passed | milliseconds ${JSON.stringify(elapsed)}`);
          continue;
        }
        const panel = (anchor: string) => shell.locator(`[data-slot="panel"][data-anchor="${anchor}"]`);
        const sidebar = panel("top-left");
        const details = panel("top-right");
        const selectPanel = async (id: string) => {
          await shell.locator(`button[data-tab-id="${id}"]`).click({ timeout: 30_000 });
        };

        const workbench = row.workbench;
        await selectPanel("architect-search");
        const search = sidebar.getByRole("textbox", { name: workbench.query, exact: true });
        await search.fill(row.renamedSpace);
        await search.press("Enter");
        await search.press("Tab");
        await sidebar.getByText(workbench.results, { exact: true }).waitFor({ timeout: 30_000 });
        await sidebar.getByText(row.renamedSpace, { exact: true }).waitFor({ timeout: 30_000 });
        measure("search");

        await selectPanel("architect-checks");
        await runValidation(details, workbench);
        measure("validation");
        await details.getByText(workbench.analysisAction, { exact: true }).click({ timeout: 30_000 });
        await details.getByText(workbench.analysisResult, { exact: true }).waitFor({ timeout: 30_000 });
        measure("analysis");

        await openReport();
        const previousReports = production ? await report.locator('[role="treeitem"][id*="architect-report.saved."]').evaluateAll(rows => rows.map(item => item.id)) : [];
        await report.getByText(row.report.generate, { exact: true }).click({ timeout: 30_000 });
        await report.getByText(row.report.example, { exact: true }).click({ timeout: 30_000 });
        await report.getByText(row.report.kind, { exact: true }).waitFor({ timeout: 30_000 });
        await report.getByText(row.report.sections, { exact: true }).waitFor({ timeout: 30_000 });
        await report.getByText(row.report.overview, { exact: true }).waitFor({ timeout: 30_000 });
        const spacesCount = new RegExp(`^[1-9]\\d* ${escapeRegex(row.report.spacesUnit)}$`);
        await report.getByText(spacesCount).waitFor({ timeout: 30_000 });
        const selectedReport = report.locator('[role="treeitem"][id*="architect-report.saved."][aria-selected="true"]' + previousReports.map(id => `:not([id=${JSON.stringify(id)}])`).join(""));
        await selectedReport.waitFor({ timeout: 30_000 });
        let exportedReport: { id: string; bullet: string } | undefined;
        if (production) {
          const reportId = /architect-report\.saved\.(report-\d+)$/.exec((await selectedReport.getAttribute("id")) ?? "")?.[1];
          assert.ok(reportId, "The selected generated report has no stable report identity.");
          exportedReport = { id: reportId, bullet: (await report.getByText(spacesCount).innerText()).trim() };
        }
        measure("report");

        await selectPanel("framework.panel.catalogue");
        const csv = await downloadFile(page, sidebar.getByText(workbench.exportCsv, { exact: true }), /\.registers\.csv$/);
        const [csvHeaders, ...csvValues] = csvParseRows(csv.toString("utf8"));
        assert.ok(csvHeaders, "The CSV has no headers.");
        const idColumn = csvHeaders.indexOf("id");
        const registerColumn = csvHeaders.indexOf("register");
        const nameColumn = csvHeaders.indexOf("name");
        assert.ok(Math.min(idColumn, registerColumn, nameColumn) >= 0, "The CSV is missing identity columns.");
        const exported = csvValues.find(cells => cells[registerColumn] === "elements" && cells[nameColumn] === row.renamedSpace);
        const exportedId = exported?.[idColumn];
        assert.ok(exportedId, "The CSV did not include the edited Space record.");
        const xlsx = await downloadFile(page, sidebar.getByText(workbench.exportXlsx, { exact: true }), /\.xlsx$/);
        requireWorkbookSpaceName(xlsx, exportedId, row.renamedSpace);
        if (production) {
          assert.ok(exportedReport);
          requireWorkbookReport(xlsx, exportedReport.id, row.report.overview, exportedReport.bullet);
        }
        measure("export");

        const importFile = async (name: string, mimeType: string, buffer: Buffer) => {
          const [chooser] = await Promise.all([
            page.waitForEvent("filechooser", { timeout: 30_000 }),
            sidebar.getByText(workbench.importFile, { exact: true }).click({ timeout: 30_000 }),
          ]);
          await chooser.setFiles({ name, mimeType, buffer });
        };
        const verifyImportedName = async (name: string) => {
          const label = pair === pairLabels[0] ? `${name} ↔ ${right}` : `${right} ↔ ${name}`;
          await Promise.all([
            grid.getByRole("textbox", { name: nameLabel(name) }).waitFor({ timeout: 30_000 }),
            graphNode(name).waitFor({ timeout: 30_000 }),
            shell.getByText(`${label} [${row.after}]`, { exact: true }).waitFor({ timeout: 30_000 }),
          ]);
          return label;
        };
        const updateCsv = csvFormatRows([["register", "id", "name"], ["elements", exportedId, workbench.importedName]]);
        await importFile("space-update.csv", "text/csv", Buffer.from(updateCsv));
        await verifyImportedName(workbench.importedName);
        measure("importCsv");

        const workbookUpdate = createRegisterWorkbook(exportedId, workbench.workbookImportedName);
        await importFile("space-update.xlsx", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", Buffer.from(workbookUpdate));
        const importedPair = await verifyImportedName(workbench.workbookImportedName);
        measure("importXlsx");

        if (production) {
          const invalidName = "space-ambiguous-identity.xlsx";
          const rejectedName = "Rejected ambiguous identity";
          const ambiguous = createAmbiguousIdentityWorkbook(exportedId, rejectedName);
          await observation.withWorkbookRefusal(requireWorkbookRefusalV1(invalidName, row.locale), async settled => {
            await Promise.all([
              settled,
              importFile(invalidName, "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", Buffer.from(ambiguous)),
            ]);
            await verifyImportedName(workbench.workbookImportedName);
            const checked = await downloadFile(page, sidebar.getByText(workbench.exportCsv, { exact: true }), /\.registers\.csv$/);
            const [headers, ...records] = csvParseRows(checked.toString("utf8"));
            assert.deepEqual(headers, csvHeaders);
            const spaces = records.filter(cells => cells[registerColumn] === "elements");
            assert.deepEqual(spaces.map(cells => cells[idColumn]).sort(),
              csvValues.filter(cells => cells[registerColumn] === "elements").map(cells => cells[idColumn]).sort());
            assert.deepEqual(spaces.filter(cells => cells[idColumn] === exportedId).map(cells => cells[nameColumn]),
              [workbench.workbookImportedName]);
            assert.ok(spaces.every(cells => !cells[nameColumn]?.startsWith(rejectedName)));
          });
        }

        if (production) {
          const file = "space-uncached-formula.xlsx";
          await observation.withWorkbookRefusal(requireWorkbookRefusalV1(file, row.locale), async settled => {
            await Promise.all([
              settled,
              importFile(file, "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", Buffer.from(createUncachedFormulaWorkbook(exportedId))),
            ]);
            await verifyImportedName(workbench.workbookImportedName);
            const checked = await downloadFile(page, sidebar.getByText(workbench.exportCsv, { exact: true }), /\.registers\.csv$/);
            const [headers, ...records] = csvParseRows(checked.toString("utf8"));
            assert.deepEqual(headers, csvHeaders);
            const spaces = records.filter(cells => cells[registerColumn] === "elements");
            assert.deepEqual(spaces.map(cells => cells[idColumn]).sort(),
              csvValues.filter(cells => cells[registerColumn] === "elements").map(cells => cells[idColumn]).sort());
            assert.deepEqual(spaces.filter(cells => cells[idColumn] === exportedId).map(cells => cells[nameColumn]),
              [workbench.workbookImportedName]);
          });
        }

        await verifyReload(workbench.workbookImportedName, importedPair);

        const documents = documentNavigationV1(page, shell);
        const originalDocumentId = await documents.active();
        await saved.locator('[data-semio-browser-document-action="new"]').click({ timeout: 30_000 });
        const newDocumentId = await documents.waitForIdentity(id => id !== originalDocumentId, 120_000);
        await grid.waitFor({ timeout: 30_000 });
        assert.equal(await grid.getByRole("textbox", { name: nameLabel(workbench.workbookImportedName) }).count(), 0, "The newly active document still shows the previous document's edited name.");
        measure("new");
        const blankLabel = row.locale.startsWith("de") ? "Leeres Raumprogramm" : "Blank program";
        const examplePicker = shell.locator('[id="playground.navbar.fixture"][role="combobox"]');
        await examplePicker.click({ timeout: 30_000 });
        await page.getByRole("option", { name: blankLabel, exact: true }).click({ timeout: 30_000 });
        await examplePicker.getByText(blankLabel, { exact: true }).waitFor({ timeout: 30_000 });
        await grid.locator("input").first().waitFor({ state: "detached", timeout: 30_000 });
        assert.equal(await grid.locator("input").count(), 0, "Blank program retained seeded spaces.");
        await selectPanel("framework.panel.catalogue");
        await sidebar.getByText(row.locale.startsWith("de") ? "Raum hinzufügen" : "Add space", { exact: true }).click({ timeout: 30_000 });
        await grid.locator("input").first().waitFor({ timeout: 30_000 });
        await saved.waitFor({ timeout: 30_000 });
        assert.equal(await documents.active(), newDocumentId, "The blank program changed the new document identity.");
        measure("blank");
        await documents.open(originalDocumentId);
        await documents.waitForIdentity(id => id === originalDocumentId, 120_000);
        await observation.awaitReady(Promise.all([
          saved.waitFor({ timeout: 30_000 }),
          grid.getByRole("textbox", { name: nameLabel(workbench.workbookImportedName) }).waitFor({ timeout: 30_000 }),
          graphNode(workbench.workbookImportedName).waitFor({ timeout: 30_000 }),
          shell.getByText(`${importedPair} [${row.after}]`, { exact: true }).waitFor({ timeout: 30_000 }),
        ]));
        measure("reopen");

        await verifyGraphGrowth(async () => {
          const add = sidebar.getByText(row.locale.startsWith("de") ? "Raum hinzufügen" : "Add space", { exact: true });
          if (!(await add.isVisible())) await selectPanel("framework.panel.catalogue");
          await add.click({ timeout: 30_000 });
        });
        measure("grow graph");

        assert.deepEqual(failures, [], row.locale);
        console.log(`${row.locale} | Architect smoke passed | milliseconds ${JSON.stringify(elapsed)}`);
      } catch (error) {
        const lastPhase = Object.keys(elapsed).at(-1);
        const label = lastPhase ? `after ${lastPhase}` : "before ready";
        const details = failures.concat(exampleTrace);
        const diagnostics = details.length ? `\n${details.join("\n")}` : "";
        throw new Error(`${row.locale} | Architect smoke failed ${label}${diagnostics}`, { cause: error });
      } finally {
        await context.close();
      }
      await verifyResponsive(browser, origin, bootPath, row, true);
      await verifyResponsive(browser, origin, bootPath, row, false);
    }
    if (production) {
      await verifyFirstLanguage(browser, origin, bootPath);
      await verifyWriterHandoff(browser, origin, bootPath);
    }
  } finally {
    await browser.close();
  }
} finally {
  close();
}
