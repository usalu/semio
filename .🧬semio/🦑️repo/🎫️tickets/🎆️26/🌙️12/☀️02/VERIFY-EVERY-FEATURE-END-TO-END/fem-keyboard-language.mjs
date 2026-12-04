import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const [dimension, portOverride] = process.argv.slice(2);
assert.ok(dimension === "2d" || dimension === "3d");
const port = portOverride === undefined ? (dimension === "2d" ? 6248 : 6249) : Number(portOverride);
assert.ok(Number.isInteger(port) && port > 0 && port <= 65535);
const url = `http://127.0.0.1:${port}/?plugin=fem${dimension}&role=editor`;
const out = fileURLToPath(new URL(`./🗑️generated/fem-keyboard-${dimension}${portOverride === undefined ? "" : "-" + port}`, import.meta.url));
const browser = await chromium.launch();
const context = new Ctx({ ...APPS[dimension], url }, browser, { out, shots: out });

try {
  await context.init();
  const bootMs = await context.boot();
  const { page } = context;
  await page.evaluate(() => document.activeElement?.blur());

  const tabTo = async (target, name) => {
    const trace = [];
    for (let step = 1; step <= 120; step++) {
      await page.keyboard.press("Tab");
      const focus = await page.evaluate(() => {
        const node = document.activeElement;
        return [node?.tagName, node?.getAttribute("role"), node?.getAttribute("aria-label") ?? node?.textContent?.trim().slice(0, 60)];
      });
      trace.push(focus);
      if (await target.evaluate(node => node === document.activeElement)) return step;
    }
    console.log(JSON.stringify({ dimension, missingKeyboardTarget: name, trace }));
    assert.fail(`${name} never received focus through Tab`);
  };

  const settings = context.btn("Settings").first();
  const settingsSteps = await tabTo(settings, "Settings");
  assert.ok(await settings.evaluate(node => node.matches(":focus-visible")));
  await page.keyboard.press("Enter");
  const language = page.getByRole("combobox", { name: "Language", exact: true }).first();
  await language.waitFor({ state: "visible", timeout: 10000 });
  const languageSteps = await tabTo(language, "Language");
  assert.ok(await language.evaluate(node => node.matches(":focus-visible")));
  await page.keyboard.press("Enter");
  const german = page.getByRole("option", { name: /Deutsch/ }).first();
  await german.waitFor({ state: "visible", timeout: 10000 });

  const keyboardState = () => german.evaluate(node => {
    const active = document.activeElement;
    const listbox = node.closest('[role="listbox"]');
    return {
      expectedOption: node.id,
      active: [active?.tagName, active?.id, active?.getAttribute("role"), active?.getAttribute("aria-activedescendant")],
      listbox: [listbox?.id, listbox?.getAttribute("aria-activedescendant")],
    };
  });
  const states = [await keyboardState()];
  let movedToGerman = false;
  for (let step = 0; step < 4; step++) {
    movedToGerman = await german.evaluate(node => node === document.activeElement ||
      (node.id !== "" && document.querySelector(":focus")?.getAttribute("aria-activedescendant") === node.id));
    if (movedToGerman) break;
    await page.keyboard.press("ArrowDown");
    states.push(await keyboardState());
  }
  console.log(JSON.stringify({ dimension, bootMs, settingsSteps, languageSteps, states }));
  assert.ok(movedToGerman, "German option received real or aria active focus");
  await page.keyboard.press("Enter");
  const translated = context.btn("Einstellungen").first();
  await translated.waitFor({ state: "visible", timeout: 15000 });
  const germanLanguage = page.getByRole("combobox", { name: "Sprache", exact: true }).first();
  await germanLanguage.waitFor({ state: "visible", timeout: 10000 });
  assert.equal(await page.getByRole("combobox", { name: "Language", exact: true }).count(), 0);

  const fatal = context.logs.filter(log => log.type === "pageerror");
  assert.deepEqual(fatal, []);
  console.log(JSON.stringify({ dimension, bootMs, settingsSteps, languageSteps, translatedControls: ["Einstellungen", "Sprache"], fatal }));
} finally {
  await browser.close();
}
