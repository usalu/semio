import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { csvParseRows } from "d3-dsv";
import { type Locator, type Page } from "playwright";
import { launchAcceptanceBrowserV1 } from "./playwright-engine.ts";
import { documentNavigationV1 } from "./document-navigation.ts";
import cases from "./pages-smoke.json" with { type: "json" };
import spec from "./large-checks.json" with { type: "json" };
import { largeChecksCsv, largeChecksRows } from "./large-checks-fixture.ts";
import { createFindingCoverageV1 } from "./finding-coverage.ts";

/** 📤️ Reads the actual register export produced by the active document. */
async function exportRegisters(page: Page, action: Locator) {
  const [download] = await Promise.all([page.waitForEvent("download", { timeout: 120_000 }), action.click({ timeout: 30_000 })]);
  try {
    const stream = await download.createReadStream();
    assert.ok(stream, "Register export has no content");
    const chunks: Buffer[] = [];
    for await (const chunk of stream) chunks.push(chunk);
    const [header, ...rows] = csvParseRows(Buffer.concat(chunks).toString("utf8"));
    const register = header.indexOf("register"), id = header.indexOf("id");
    assert.ok(register >= 0 && id >= 0, "Register export is missing its identity columns");
    return rows.map(row => ({ register: row[register], id: row[id] }));
  } finally { await download.delete(); }
}

/** 🔎️ Confirms the authored requirement identities survived export. */
async function exportRequirements(page: Page, action: Locator): Promise<void> {
  const rows = await exportRegisters(page, action);
  const found = rows.filter(row => row.register === "requirements" && row.id?.startsWith(spec.idPrefix)).map(row => row.id);
  assert.equal(found.length, spec.requirementCount, "Import did not retain the complete requirements fixture");
  assert.deepEqual(found.sort(), largeChecksRows().slice(1).map(row => row[1]).sort(), "Imported requirement IDs differ from the fixture");
}

async function requireCompleteFindings(details: Locator, expected: string, timeout: number): Promise<void> {
  const count = spec.requirementCount + spec.baselineFindings;
  const retained = details.getByText(expected, { exact: true });
  const partial = details.getByText(new RegExp(`(?:Showing [0-9]+ of ${count} findings|[0-9]+ von ${count} Hinweisen)`));
  await retained.or(partial).waitFor({ timeout });
  if (!(await retained.isVisible())) throw new Error(`The saved result is incomplete. ${await partial.textContent({ timeout: 5_000 })}`);
}

async function verifyFindingWindow(details: Locator, last: boolean): Promise<void> {
  const window = details.locator('[data-tree-window-key$="architect-checks.entries"]');
  await window.waitFor({ timeout: 30_000 });
  await window.evaluate((section, end) => {
    let scroll = section.parentElement;
    while (scroll && !(scroll.scrollHeight > scroll.clientHeight && /^(auto|scroll)$/.test(getComputedStyle(scroll).overflowY))) {
      scroll = scroll.parentElement;
    }
    if (!scroll) throw new Error("The finding list has no scrollable viewport.");
    const bounds = section.getBoundingClientRect();
    const viewport = scroll.getBoundingClientRect();
    const top = scroll.scrollTop + bounds.top - viewport.top - scroll.clientTop;
    scroll.scrollTop = end ? top + bounds.height - scroll.clientHeight : top;
  }, last);

  const number = String(last ? spec.requirementCount : 1).padStart(6, "0");
  const id = `${spec.idPrefix}${number}`;
  await details.getByText(`Acceptance requirement ${number}`, { exact: true }).waitFor({ timeout: 30_000 });
  const diagnostic = details.locator('[role="treeitem"][id*="architect-checks.diagnostic."]').filter({ hasText: id });
  await diagnostic.getByText(/requirement\.orphan/).waitFor({ timeout: 30_000 });
}

/** 🔎️ Visits overlapping accessible windows and proves every reopened fixture finding. */
async function verifyAllFindings(details:Locator,locale:string):Promise<void>{
  const deadline=Date.now()+600_000,remaining=()=>Math.max(1,Math.min(20_000,deadline-Date.now()));
  assert.equal(spec.baselineFindings,1,"The exhaustive baseline contract changed");
  const program=details.locator('[data-tree-window-key$="architect-checks.document"]');
  const baseline=program.locator('[role="treeitem"][id*="architect-checks.diagnostic."]');
  await baseline.first().waitFor({timeout:remaining()});
  assert.equal(await baseline.count(),1,"Expected one program finding");
  const language=locale.startsWith("de")?"de":"en";
  const messages=inlineFixture.locales[language];
  assert.match(await baseline.textContent()??"",/meta\.empty_title/,"Unexpected program finding");
  assert.ok((await baseline.textContent()??"").includes(messages.baseline),"Program finding message changed");
  assert.match(await baseline.getAttribute("id")??"",/architect-checks\.diagnostic\.0(?!\d)/,"Program finding ordinal changed");
  await verifyFindingWindow(details,false);
  const section=details.locator('[data-tree-window-key$="architect-checks.entries"]');
  const expected=largeChecksRows().slice(1).map(row=>row[1]!);
  const coverage=createFindingCoverageV1(expected,spec.idPrefix,{firstOrdinal:1,message:id=>messages.prefix+id+messages.suffix});
  let announced=0;
  for(let step=0;step<spec.requirementCount;step++){
    assert.ok(Date.now()<deadline,"Exhaustive finding traversal timed out");
    const sample=await section.evaluate(element=>{
      const total=Number(element.getAttribute("data-tree-window-total")),offset=Number(element.getAttribute("data-tree-window-offset")),length=Number(element.getAttribute("data-tree-window-length"));
      const rows=Array.from(element.querySelectorAll<HTMLElement>('[role="treeitem"][id*="architect-checks.diagnostic."]')).map(row=>({key:row.id,text:row.textContent??""}));
      return {total,offset,length,rows};
    });
    assert.equal(sample.total,spec.requirementCount,"Unexpected finding window total");
    assert.ok(Number.isSafeInteger(sample.offset)&&Number.isSafeInteger(sample.length)&&sample.offset>=0&&sample.length>0&&sample.offset+sample.length<=sample.total,"Invalid finding window bounds");
    const count=coverage.observe(sample.rows);
    if(count-announced>=100||count===expected.length){console.log(`${locale}: reopened Checks identities ${count}/${expected.length}`);announced=count}
    if(count===expected.length){coverage.finish();return}
    const move=await section.evaluate(element=>{
      let scroll=element.parentElement;
      while(scroll&&!(scroll.scrollHeight>scroll.clientHeight&&/^(auto|scroll)$/.test(getComputedStyle(scroll).overflowY)))scroll=scroll.parentElement;
      if(!scroll)throw Error("The finding list has no scrollable viewport");
      const rows=Array.from(element.querySelectorAll<HTMLElement>("[data-tree-window-row]")).filter(row=>row.closest("[data-tree-window-key]")===element);
      const last=rows.at(-1);if(!last)throw Error("No materialized finding group to advance");
      const before=scroll.scrollTop,viewport=scroll.getBoundingClientRect(),target=before+last.getBoundingClientRect().top-viewport.top-scroll.clientTop;
      scroll.scrollTop=target;return {before,after:scroll.scrollTop};
    });
    assert.ok(move.after>move.before,"Finding traversal stalled before all identities were observed");
    await details.page().waitForFunction(prior=>{const el=document.querySelector('[data-tree-window-key$="architect-checks.entries"]');return !!el&&Number(el.getAttribute("data-tree-window-offset"))>prior},sample.offset,{timeout:remaining()});
  }
  throw Error("Exhaustive finding traversal exceeded its step bound");
}

const inlineFixture=JSON.parse(await readFile(resolve("✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔬️analysis/🧪️tests/inline.json"),"utf8")) as { locales: Record<"en" | "de",{baseline:string;prefix:string;suffix:string}> };

const checkout = process.argv[2];
assert.ok(checkout, "A packed Pages checkout argument is required");
assert.ok(existsSync(join(checkout, "index.html")), "The Pages checkout has no published index.html");
const manifest = join(checkout, "semio-site.json");
assert.ok(existsSync(manifest), "The Pages checkout has no packed release manifest");
const { release } = JSON.parse(await readFile(manifest, "utf8"));
assert.ok(typeof release === "string" && /^[a-f0-9]{12}$/.test(release), "Invalid packed release identifier");
const bootPath = `/r/${release}/semio-boot.js`;
assert.ok(existsSync(join(checkout, "r", release, "semio-boot.js")), "Packed bootstrap is missing");
const host = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite } = await import(pathToFileURL(host).href);
const { server, origin } = await serveStaticSite(checkout);
try {
  const browser = await launchAcceptanceBrowserV1();
  try {
    for (const row of cases) {
      const context = await browser.newContext({ locale: row.locale, viewport: { width: 1440, height: 900 } });
      let phase = "boot";
      const failures: string[] = [];
      try {
        const page = await context.newPage();
        let bootstrapped = false;
        page.on("pageerror", error => failures.push(error.message));
        page.on("console", message => { if (message.type() === "error" || /^input #\d+ .* refused: /.test(message.text())) failures.push(message.text()); });
        page.on("response", response => { const url = new URL(response.url()); if (url.origin === origin && url.pathname === bootPath && response.ok()) bootstrapped = true; if (url.origin === origin && response.status() >= 400) failures.push(`${response.status()} ${url.pathname}`); });
        await page.goto(origin + row.path);
        const shell = page.locator("[data-shell-id][data-shell-ready]");
        await shell.waitFor({ timeout: 120_000 });
        assert.ok(bootstrapped, "The packed bootstrap was not loaded");
        const grid = shell.getByRole("grid", { name: row.register, exact: true });
        const demoSpace = grid.getByRole("textbox").and(page.locator(`input[value=${JSON.stringify(row.spaces[0])}]`));
        await demoSpace.waitFor({ timeout: 120_000 });
        phase = "blank program";
        const picker = shell.locator('[id="playground.navbar.fixture"][role="combobox"]');
        const blank = row.locale.startsWith("de") ? "Leeres Raumprogramm" : "Blank program";
        await picker.click({ timeout: 30_000 });
        await page.getByRole("option", { name: blank, exact: true }).click({ timeout: 30_000 });
        await picker.getByText(blank, { exact: true }).waitFor({ timeout: 30_000 });
        await demoSpace.waitFor({ state: "detached", timeout: 30_000 });
        const sidebar = shell.locator('[data-slot="panel"][data-anchor="top-left"]');
        const details = shell.locator('[data-slot="panel"][data-anchor="top-right"]');
        const panel = async (id: string) => shell.locator(`button[data-tab-id="${id}"]`).click({ timeout: 30_000 });
        await panel("framework.panel.catalogue");
        const exportCsv = sidebar.getByText(row.workbench.exportCsv, { exact: true });
        const blankRows = await exportRegisters(page, exportCsv);
        assert.deepEqual(blankRows.filter(row => row.register === "elements" || row.register === "adjacencies" || row.register === "requirements"), [], "The blank program still contains authored demo rows");
        phase = "import";
        const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 30_000 }), sidebar.getByText(row.workbench.importFile, { exact: true }).click({ timeout: 30_000 })]);
        await chooser.setFiles({ name: "large-checks.csv", mimeType: "text/csv", buffer: Buffer.from(largeChecksCsv()) });
        const saved = shell.locator('[data-semio-browser-documents="saved"]');
        await saved.waitFor({ timeout: 300_000 });
        phase = "verify imported source";
        await exportRequirements(page, exportCsv);
        phase = "validation";
        await panel("architect-checks");
        await details.getByText(row.workbench.validationAction, { exact: true }).click({ timeout: 30_000 });
        const expected = `${row.workbench.validationFindings}${spec.requirementCount + spec.baselineFindings}`;
        await requireCompleteFindings(details, expected, 180_000);
        await saved.waitFor({ timeout: 120_000 });
        phase = "archive reopen";
        const documents = documentNavigationV1(page, shell);
        const documentId = await documents.active();
        await saved.locator('[data-semio-browser-document-action="new"]').click({ timeout: 30_000 });
        await documents.waitForIdentity(id => id !== documentId, 120_000);
        await documents.open(documentId);
        await documents.waitForIdentity(id => id === documentId, 120_000);
        await saved.waitFor({ timeout: 120_000 });
        await panel("architect-checks");
        await requireCompleteFindings(details, expected, 120_000);
        phase="exhaustive reopened findings";
        await verifyAllFindings(details,row.locale);
        phase = "reopened finding windows";
        await verifyFindingWindow(details, false);
        await verifyFindingWindow(details, true);
        await panel("framework.panel.catalogue");
        await exportRequirements(page, exportCsv);
        assert.deepEqual(failures, [], "Browser errors or refused commands occurred");
        console.log(`${row.locale}: imported and reopened ${spec.requirementCount} requirements, ${spec.requirementCount + spec.baselineFindings} findings`);
      } catch (error) {
        throw new Error(`${row.locale}: large Checks acceptance failed during ${phase}${failures.length ? `\n${failures.join("\n")}` : ""}`, { cause: error });
      } finally { await context.close(); }
    }
  } finally { await browser.close(); }
} finally { server.closeAllConnections(); server.close(); }
