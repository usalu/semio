/** 🧩️ The new parts of build 18, one named part each, pictures and a JSON of what was read. usage: BASE=url bun new-parts-1229.mjs [other,ifc,german,phase,trim,widths,pages,touch,refusals]  (writes acc1229/parts/<port>/<part>.json) */
import { join } from "node:path";
import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";
import { launch, visit, out, save, TAG } from "./lib-1229.mjs";
import { ifcElements } from "./rooms-compare-1229.mjs";
import { officeProfileFailures } from "./office-profile-gate.mjs";

const officeSpec = JSON.parse(readFileSync(fileURLToPath(new URL("./office-profile-spec.json", import.meta.url)), "utf8"));
const oracle = fileURLToPath(new URL("./office-profile-oracle.py", import.meta.url));
let interrupted = false;
async function inspectOffice(first, saved, output) {
  const reader = process.env.SEMIO_IFC_READER ?? "uv";
  if (!["uv", "installed"].includes(reader)) throw new Error("Unknown IFC reader");
  rmSync(output, { force: true });
  const tool = reader === "installed" ? ["python", "--", oracle, first, saved, output] : ["uv", "--", "run", "--offline", "--no-project", "--python", "3.12", "--with", "ifcopenshell==0.8.4.post1", "python", oracle, first, saved, output];
  const child = spawn("repo", ["tools", "exec", "--light", ...tool], { env: { ...process.env, PYTHONDONTWRITEBYTECODE: "1" }, stdio: ["ignore", "pipe", "pipe"] });
  let errors = ""; child.stdout.on("data", chunk => process.stdout.write(chunk)); child.stderr.on("data", chunk => { const text = chunk.toString(); errors = (errors + text).slice(-4000); process.stderr.write(text); });
  const stop = () => { interrupted = true; process.exitCode = 130; child.kill(); }; process.once("SIGINT", stop); process.once("SIGTERM", stop);
  try { const code = await new Promise((resolve, reject) => { child.once("error", reject); child.once("exit", resolve); }); if (code !== 0) throw new Error("IFC oracle failed: " + (errors.trim() || code)); }
  finally { process.off("SIGINT", stop); process.off("SIGTERM", stop); }
  return JSON.parse(readFileSync(output, "utf8"));
}

const folder = out("parts", TAG), browser = await launch();
const pickRow = async (run, name) => {
  await run.driver.panel("Outliner"); await run.page.waitForTimeout(1000);
  const row = run.page.getByRole("treeitem", { name }).or(run.page.getByText(name, { exact: true })).locator("visible=true").first();
  await row.scrollIntoViewIfNeeded(); await row.click(); await run.page.waitForTimeout(1500); await run.driver.properties(); await run.page.waitForTimeout(1500);
};
const enter = async (run, key, value, leave = "Enter") => {
  const field = run.driver.node(`bim-properties.${key}.input`); await field.click(); await run.page.keyboard.press("ControlOrMeta+a"); await run.page.keyboard.type(value); await run.page.keyboard.press(leave); await run.page.waitForTimeout(2500);
  return field.inputValue().catch(() => null);
};
const alerts = (run) => run.page.locator('[role="alert"], [data-slot="window-tool-step"], [data-slot="window-tool-result"]').allInnerTexts().then((texts) => [...new Set(texts.map((t) => t.trim()).filter(Boolean))]);
const element = (model, kind, name) => Object.entries(model[kind]).find(([, row]) => row.name === name);

const parts = {
  async other(report) {
    const run = await visit(browser, folder, { example: "house" });
    await pickRow(run, "Ground Spine");
    report.typed = [];
    for (const name of ["Spine One", "Spine Two", "Spine Three"]) {
      report.typed.push({ name, shown: await enter(run, "name", name), said: await alerts(run) });
    }
    await run.shot("other-storey");
    const model = await run.model(); report.stored = Object.values(model.walls).filter((w) => /Spine/.test(w.name)).map((w) => [w.name, w.storey]);
    await run.close();
  },
  async ifc(report) {
    const run = await visit(browser, folder, { example: "office" });
    const source = await run.model("office.json"), bytes = await run.download("office.ifc", "ifc4");
    report.source = { beams: Object.keys(source.beams ?? {}).length, profiles: Object.entries(source.beams ?? {}).filter(([, b]) => /canopy/i.test(b.name)).map(([id, b]) => [id, b.name, b.beam_type ?? b.type ?? b.profile]) };
    const found = [...ifcElements(bytes.toString("utf8")).values()].filter((e) => e.type === "IFCBEAM");
    report.ifcBeams = found.length;
    await run.driver.idle();
    await run.driver.chooseFile(join(folder, "office.ifc"), async () => { await run.page.locator('[id="ui.menuBar.file"]').click(); await run.page.getByRole("menuitem", { name: /Open|ffnen/u }).first().click(); });
    await run.page.waitForTimeout(45000); await run.shot("ifc-reopened"); report.said = await alerts(run);
    await run.driver.show("world"); await run.shot("ifc-reopened-3d");
    const again = await run.model("office-reopened.json");
    report.reopened = { beams: Object.keys(again.beams ?? {}).length, canopy: Object.values(again.beams ?? {}).filter((b) => /canopy/i.test(b.name)), types: again.beam_types ?? again.profiles };
    report.text = bytes.toString("utf8").split("\n").filter((l) => /HEA ?300/.test(l)).slice(0, 8);
    await run.driver.idle(); await run.page.waitForTimeout(5000); await run.page.reload(); await run.ready(40000);
    const saved = await run.model("office-saved.json");
    await run.download("office-saved.ifc", "ifc4");
    report.saved = { beams: Object.keys(saved.beams ?? {}).length };
    const ifc = await inspectOffice(join(folder, "office.ifc"), join(folder, "office-saved.ifc"), join(folder, "office-profile-oracle.json"));
    report.gateFailures = officeProfileFailures({ spec: officeSpec, source, reopened: again, saved, ifc });
    report.ifcOracle = { version: ifc.version, first: ifc.first.targets, saved: ifc.saved.targets };
    await run.close();
  },
  async german(report) {
    const run = await visit(browser, folder, { language: "de" });
    const before = await run.model("de.json"), [id, wall] = Object.entries(before.walls)[0];
    await pickRow(run, wall.name);
    report.wall = [id, wall.name]; report.typed = [];
    for (const value of ["0; 0 → 7,5; 0", "0; 0 → 8,25; 0", "0; 0 → 7,5; 0"]) {
      const shown = await enter(run, "axis", value); const model = await run.model("de-after.json");
      report.typed.push({ value, shown, stored: model.walls[id].axis ?? model.walls[id], said: await alerts(run) });
    }
    await run.shot("german-axis"); await run.close();
  },
  async phase(report) {
    for (const language of ["en", "de"]) {
      const run = await visit(browser, folder, { language });
      const model = await run.model("p.json"), wall = Object.values(model.walls)[0];
      await pickRow(run, wall.name);
      const input = run.page.locator('[data-ui-node-key*="bim-properties.phase"][data-ui-node-key$=".input"], [id*="bim-properties.phase"][id$=".input"]').first();
      await input.scrollIntoViewIfNeeded(); await input.click(); await run.page.waitForTimeout(1000);
      report[language] = await run.page.getByRole("option").allInnerTexts(); await run.shot(`phase-${language}`); await run.close();
    }
  },
  async trim(report) {
    const run = await visit(browser, folder);
    const model = await run.model("t.json"), [id, wall] = Object.entries(model.walls)[0];
    await pickRow(run, wall.name); report.typed = [];
    for (const name of ["  Trim One  ", " Trim Two", "Trim Three   "]) { const shown = await enter(run, "name", name); report.typed.push({ name, shown, stored: (await run.model("t2.json")).walls[id].name }); }
    await run.close();
  },
  async widths(report) {
    for (const [width, height] of [[1600, 1000], [900, 700], [700, 800]]) {
      const run = await visit(browser, folder, { example: "house", viewport: { width, height } });
      await run.shot(`w${width}-boot`);
      const state = async (tag) => {
        await run.shot(`w${width}-${tag}`);
        return run.page.evaluate(() => [...document.querySelectorAll('[data-slot="panel-tab-button"], [role="tab"], [data-slot="window"]')].map((e) => { const b = e.getBoundingClientRect(); return [(e.getAttribute("data-slot") ?? e.getAttribute("role")), e.innerText.slice(0, 20), Math.round(b.left), Math.round(b.width), Math.round(b.right)]; }).filter((r) => r[3] > 0).slice(0, 40));
      };
      try {
        await run.driver.panel("Outliner"); report[`${width}-outliner`] = await state("outliner");
        const tree = run.page.getByRole("treeitem").locator("visible=true").first(); const box = await tree.boundingBox();
        if (box) { await run.page.mouse.move(box.x + 40, box.y + 60); await run.page.mouse.wheel(0, 900); await run.page.waitForTimeout(1500); await run.shot(`w${width}-outliner-scrolled`); }
        await run.driver.properties(); await run.page.waitForTimeout(1000); report[`${width}-properties`] = await state("properties");
      } catch (error) { report[`${width}-stopped`] = error.message.split("\n")[0]; await run.shot(`w${width}-stopped`); }
      await run.close();
    }
  },
  async pages(report) {
    const run = await visit(browser, folder, { example: "house", viewport: { width: 1600, height: 700 } });
    const scroll = () => run.page.evaluate(() => [...document.querySelectorAll("*")].filter((e) => e.scrollTop > 0).map((e) => [e.getAttribute("data-slot") ?? e.id ?? e.tagName, Math.round(e.scrollTop)]));
    const focused = () => run.page.evaluate(() => { const e = document.activeElement; return `${e?.tagName} ${e?.getAttribute("role")} ${e?.innerText?.slice(0, 40)}`; });
    for (const panel of ["Outliner", "Properties"]) {
      if (panel === "Outliner") { await run.driver.panel("Outliner"); await run.page.getByRole("treeitem").locator("visible=true").first().click(); }
      else { await run.driver.panel("Outliner"); await pickRow(run, "Ground Spine"); await run.driver.node("bim-properties.name.input").click(); }
      await run.page.waitForTimeout(1000);
      const log = report[panel] = { focus: await focused(), before: await scroll() };
      for (const key of ["PageDown", "PageDown", "PageUp"]) { await run.page.keyboard.press(key); await run.page.waitForTimeout(1200); (log[key + (log[key] ? "-2" : "")] = await scroll()); }
      await run.shot(`pages-${panel}`);
    }
    await run.close();
  },
  async touch(report) {
    const run = await visit(browser, folder);
    const before = await run.model("touch.json");
    await run.driver.show("world");
    const session = await run.context.newCDPSession(run.page); await session.send("Emulation.setTouchEmulationEnabled", { enabled: true });
    const at = await run.driver.within("world", 0.45, 0.6), touch = (type, x, y) => session.send("Input.dispatchTouchEvent", { type, touchPoints: type === "touchCancel" || type === "touchEnd" ? [] : [{ x, y }] });
    await touch("touchStart", ...at); await run.page.waitForTimeout(150); await touch("touchEnd"); await run.page.waitForTimeout(1500); await run.shot("touch-picked");
    await touch("touchStart", ...at); for (let i = 1; i <= 6; i += 1) { await touch("touchMove", at[0] + i * 12, at[1]); await run.page.waitForTimeout(60); }
    await run.shot("touch-dragging"); await touch("touchCancel"); await run.page.waitForTimeout(1500);
    await session.send("Emulation.setTouchEmulationEnabled", { enabled: false });
    const still = await run.driver.surface("world").screenshot();
    for (let i = 1; i <= 8; i += 1) { await run.page.mouse.move(at[0] + 100 + i * 10, at[1] - i * 8); await run.page.waitForTimeout(100); }
    await run.page.waitForTimeout(1500); await run.shot("touch-after-move");
    writeFileSync(join(folder, "touch-still.png"), still);
    await run.page.mouse.click(at[0] + 260, at[1] - 200); await run.page.waitForTimeout(2000); await run.shot("touch-after-click");
    const after = await run.model("touch-after.json");
    report.changed = Object.keys(after).filter((k) => JSON.stringify(after[k]) !== JSON.stringify(before[k]));
    report.said = await alerts(run); await run.close();
  },
  async refusals(report) {
    for (const language of ["en", "de"]) {
      const run = await visit(browser, folder, { language }), { driver, page } = run;
      report[language] = {};
      await driver.boot(); await driver.drawOuterWalls(); await driver.idle();
      for (const [name, id] of [["pad", "armBuildingPad"], ["cloud", "armRevisionCloud"]]) {
        try {
          for (const menu of ["create", "tools", "actions", "view", "edit"]) {
            await page.locator(`[id="ui.menuBar.${menu}"]`).first().click(); await page.waitForTimeout(400);
            const row = page.locator(`[role="menu"] [id="window-action.${id}"], [role="menu"] [id^="command."][id$=".${id}"]`).first();
            if (await row.count()) { await row.click(); break; }
            await page.keyboard.press("Escape");
          }
          await page.waitForTimeout(1500); await driver.drag(driver.at(1, 1), driver.at(4, 4)); await page.waitForTimeout(3000);
          report[language][name] = await alerts(run); await run.shot(`refusal-${name}-${language}`); await driver.idle();
        } catch (error) { report[language][name] = error.message.split("\n")[0]; await run.shot(`refusal-${name}-${language}-stopped`); }
      }
      await run.close();
    }
  },
};

for (const name of (process.argv[2] ?? Object.keys(parts).join(",")).split(",")) {
  const report = {};
  try { await parts[name](report); } catch (error) { report.stopped = error.message.split("\n")[0]; for (const context of browser.contexts()) { await context.pages()[0]?.screenshot({ path: join(folder, `${name}-stopped.png`) }).catch(() => {}); } }
  for (const context of browser.contexts()) await context.close();
  if (name === "ifc" && ("stopped" in report || !Array.isArray(report.gateFailures) || report.gateFailures.length)) { if (!interrupted) process.exitCode = 1; console.error("FAIL ifc:", report.stopped ?? report.gateFailures?.join("; ") ?? "missing gate results"); }
  save(folder, `${name}.json`, report); console.log(name, JSON.stringify(report).slice(0, 700));
  if (interrupted) break;
}
await browser.close();
