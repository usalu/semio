/** 🧑‍🦯️ Runs the independent axe-core browser checks on Energy's editor and open File menu. */
import {strict as assert} from "node:assert";
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {args, chromium} from "./site-context.ts";
import {actionVisibility} from "./accessibility-geometry.ts";
import cases from "./accessibility-viewports.json";

const [site, report, ...languages] = process.argv.slice(2);
assert.ok(site && report, "Expected the Pages directory and accessibility report path");
const variants = cases.languages;
assert.ok(languages.every(language => variants.some(variant => variant.language === language)), "Expected en or de");
const {server, url} = await serveStaticSite(resolve(site));
const browser = await chromium.launch({headless: true, args});
try {
  const results = [];
  for (const {language, locale, file, compact} of variants.filter(variant => !languages.length || languages.includes(variant.language))) {
    const page = await browser.newPage({locale, viewport: cases.desktop});
    try {
      await page.goto(`${url}?plugin=energy`, {waitUntil: "domcontentloaded"});
      await page.locator(`html[lang="${language}"][data-semio-os-ready]`).waitFor({state: "attached", timeout: 45_000});
      const viewport = page.locator('[data-surface-id*="energy.model.3d"][data-engagement-viewport]').first();
      await viewport.waitFor({state: "visible", timeout: 15_000});
      const selection = async () => {
        const raw = await viewport.getAttribute("data-selection-json", {timeout: 2000});
        assert.ok(raw, `${language}: the 3D preview exposes selection state`);
        const {selectedIds} = JSON.parse(raw);
        assert.ok(Array.isArray(selectedIds), `${language}: the 3D preview exposes selected instance IDs`);
        return selectedIds;
      };
      const initialSelection = await selection();
      await viewport.evaluate((host, label) => {
        const document = host.ownerDocument;
        const button = document.createElement("button");
        button.dataset.previewFocusProbe = "";
        button.type = "button";
        button.textContent = label;
        Object.assign(button.style, {position: "absolute", insetInlineStart: "50%", top: "50%", zIndex: "999"});
        const lifecycle = new AbortController();
        button.addEventListener("pointerdown", event => {
          button.dataset.keptFocus = String(event.isTrusted && document.activeElement === button);
        }, {once: true});
        button.addEventListener("dblclick", event => {
          button.dataset.trustedDoubleClick = String(event.isTrusted);
        }, {once: true});
        document.addEventListener("keydown", event => {
          if (event.key !== "F10" || !event.shiftKey || event.target !== button) return;
          button.dataset.keptShortcut = String(event.isTrusted && !event.defaultPrevented);
          event.preventDefault();
        }, {signal: lifecycle.signal});
        button.addEventListener("preview-focus-probe-dispose", () => lifecycle.abort(), {once: true});
        host.append(button);
      }, language === "de" ? "Fokusprüfung" : "Focus check");
      const probe = viewport.locator("[data-preview-focus-probe]");
      const previewFocus = {pointerFocus: false, contextShortcut: false, doubleClick: false, selectionPreserved: false};
      try {
        await probe.focus();
        await probe.click();
        previewFocus.pointerFocus = await probe.getAttribute("data-kept-focus") === "true";
        assert.ok(previewFocus.pointerFocus, `${language}: the embedded control keeps focus during a trusted pointer press`);
        await probe.press("Shift+F10");
        previewFocus.contextShortcut = await probe.getAttribute("data-kept-shortcut") === "true";
        assert.ok(previewFocus.contextShortcut, `${language}: the embedded control keeps its trusted context shortcut`);
        await probe.dblclick();
        previewFocus.doubleClick = await probe.getAttribute("data-trusted-double-click") === "true";
        assert.ok(previewFocus.doubleClick, `${language}: the embedded control receives a trusted double-click`);
        assert.deepEqual(await selection(), initialSelection, `${language}: using the embedded control preserves model selection`);
        previewFocus.selectionPreserved = true;
      } finally {
        await probe.evaluate(element => {
          element.dispatchEvent(new Event("preview-focus-probe-dispose"));
          element.remove();
        });
      }
      await page.addScriptTag({path: require.resolve("axe-core")});
      const scan = (view: string) => page.evaluate(async ({language, view}) => {
        const axe = (window as Window & {axe: typeof import("axe-core")}).axe;
        const result = await axe.run(document, {runOnly: {type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"]}});
        return {language, view, viewport: {width: window.innerWidth, height: window.innerHeight}, engine: result.testEngine, passed: result.passes.length, incomplete: result.incomplete.map(item => item.id), violations: result.violations.map(item => ({id: item.id, impact: item.impact, description: item.description, nodes: item.nodes.map(node => ({target: node.target, summary: node.failureSummary, html: node.html.slice(0, 500)}))}))};
      }, {language, view});
      results.push({...await scan("editor"), previewFocus});
      await page.getByRole("menuitem", {name: file, exact: true}).first().click();
      await page.getByRole("menu").first().waitFor({state: "visible", timeout: 10_000});
      results.push(await scan("file menu"));
      await page.keyboard.press("Escape");
      await page.locator('[role="menu"]:visible').first().waitFor({state: "hidden", timeout: 10_000});

      await page.setViewportSize(cases.phone);
      const trigger = page.locator('button[id^="ui.menuBar."][id$=".compact"]');
      await trigger.waitFor({state: "visible", timeout: 15_000});
      assert.equal(await trigger.count(), 1, `${language}: one compact trigger`);
      assert.equal(await trigger.getAttribute("aria-haspopup"), "menu");
      assert.equal(await trigger.innerText(), compact);
      results.push(await scan("compact editor"));

      const triggerId = await trigger.getAttribute("id");
      assert.ok(triggerId, `${language}: compact trigger has an ID`);
      await page.keyboard.press("F10");
      assert.equal(await trigger.evaluate(element => element.ownerDocument.activeElement === element), true, `${language}: F10 focuses the compact trigger`);
      await page.keyboard.press("Enter");
      const popup = page.locator('[role="menu"]:visible');
      await popup.first().waitFor({state: "visible", timeout: 10_000});
      assert.equal(await popup.count(), 1, `${language}: one compact popup`);
      assert.equal(await trigger.getAttribute("aria-expanded"), "true");
      const controlledId = await trigger.getAttribute("aria-controls");
      assert.ok(controlledId, `${language}: compact trigger identifies its popup`);
      assert.equal(await popup.getAttribute("id"), controlledId);
      assert.equal(await trigger.evaluate((element, id) => {
        const owner = element.closest("[data-shell-id]");
        const controlled = element.ownerDocument.getElementById(id);
        return !!owner && controlled?.closest("[data-shell-id]") === owner;
      }, controlledId), true, `${language}: popup belongs to the same shell`);
      const actions = popup.locator('[role="menuitem"], [role="menuitemcheckbox"], [role="menuitemradio"]');
      const count = await actions.count();
      assert.ok(count > 0, `${language}: compact menu has actions`);
      let checked = 0;
      for (let index = 0; index < count; index++) {
        const action = actions.nth(index);
        if (!await action.isEnabled()) continue;
        await action.scrollIntoViewIfNeeded();
        const visibility = await action.evaluate(actionVisibility);
        assert.ok(visibility.ok, `${language}: clipped compact action ${index}: ${visibility.reason}`);
        checked++;
      }
      assert.ok(checked > 0, `${language}: compact menu has an enabled action`);
      results.push(await scan("compact menu"));
      await page.keyboard.press("Escape");
      await popup.first().waitFor({state: "hidden", timeout: 10_000});
      assert.equal(await trigger.getAttribute("aria-expanded"), "false");
      await page.keyboard.press("F10");
      assert.equal(await trigger.evaluate(element => element.ownerDocument.activeElement === element), true, `${language}: F10 returns to the compact trigger`);
      await page.keyboard.press("Enter");
      await popup.first().waitFor({state: "visible", timeout: 10_000});
      assert.equal(await trigger.getAttribute("id"), triggerId, `${language}: trigger ID is stable`);
      assert.equal(await trigger.getAttribute("aria-controls"), controlledId, `${language}: popup association is stable`);
      assert.equal(await popup.getAttribute("id"), controlledId);
      await page.keyboard.press("Escape");
      await popup.first().waitFor({state: "hidden", timeout: 10_000});
    } finally {
      await page.close();
    }
  }
  assert.equal(results.length, variants.filter(variant => !languages.length || languages.includes(variant.language)).length * cases.views.length, "Every requested locale must complete desktop and compact axe checks");
  await Bun.write(report, JSON.stringify(results, null, 2) + "\n");
  for (const result of results) console.log(JSON.stringify({language: result.language, view: result.view, passed: result.passed, incomplete: result.incomplete, violations: result.violations.map(item => [item.id, item.impact, item.nodes.length])}));
  assert.ok(results.every(result => result.violations.length === 0), `Accessibility findings recorded in ${report}`);
} finally {
  await browser.close();
  await new Promise<void>(done => server.close(() => done()));
}
