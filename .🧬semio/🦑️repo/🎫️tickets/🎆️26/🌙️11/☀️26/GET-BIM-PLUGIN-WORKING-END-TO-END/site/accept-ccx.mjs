/** 🧪️ Acceptance of what the combined tree (`ccx`) adds to the BIM editor, in the installed Chrome, one browser, one context per language and scenario: keyboard drawing with snapping, the outliner following a selection,
 * the new features through the menu bar, the stale values of `model-graph-dependency-audit-1224.md` (edit alone, read, reload, read) and the section's updating mark. usage from the repository root:
 * bun accept-ccx.mjs <url> <folder> [en,de]; exit 1 names every failed check. GROUP=gate|features|values runs one group in the languages it needs (`GROUPS`), ONLY=keyboard,stale-s3 some scenarios. */
import { createRequire } from "node:module";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join, resolve } from "node:path";
import { createDriver } from "../bim-editor-driver.ts";
import { placed, readHouse, unplaced } from "./ifc-walls.mjs";
import { readCameras, toPixel } from "./wall3d.mjs";

const [address, out, languages = "en,de"] = process.argv.slice(2);
if (!address || !out) { console.error("usage: bun accept-ccx.mjs <url> <folder for pictures> [en,de]"); process.exit(2); }
const url = address.replace(/\/+$/u, "");
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const failed = [];
const SUBSET = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any";
const UNITS = `${SUBSET}/🚪️io/📥️import/🏗️ifc/📏️units/🧫️fixtures/🔣️.json`;

//#region 🔖️Session
async function session(language, name, run) {
  const folder = resolve(out, language, name); mkdirSync(folder, { recursive: true });
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: language === "de" ? "de-DE" : "en-GB", acceptDownloads: true });
  await context.addInitScript(readCameras);
  const page = await context.newPage(), errors = [], refused = [];
  page.setDefaultTimeout(15000);
  page.on("pageerror", (error) => errors.push(String(error).slice(0, 160)));
  page.on("console", (line) => line.type() === "error" && errors.push(line.text().slice(0, 160)));
  context.on("response", (reply) => reply.status() >= 400 && refused.push(`${reply.status()} ${decodeURI(new URL(reply.url()).pathname).slice(-60)}`));
  const driver = createDriver(page, url, folder, language);
  const say = (en, de) => (language === "de" ? de : en);
  const stopped = () => errors.some((line) => /semio-plugin panic|actor-poll\.terminal|guest of actor .* is dead|UnsupportedOwner|InvariantViolated/u.test(line));

  const check = async (id, holds, expected, actual) => {
    console.log(`${language} ${holds ? "ok" : "FAILED"} ${id}${!holds && stopped() ? " (component stopped)" : ""}: expected ${expected}, actual ${actual}`);
    if (!holds) { failed.push(`${language} ${id}`); await page.screenshot({ path: join(folder, `${id}-failed.png`) }).catch(() => {}); }
  };
  /** 🧯️ One check: whatever it throws fails it by name, and the next one starts from a clean tool and no open menu. */
  const step = async (id, expected, body) => {
    if (process.env.SKIP && new RegExp(process.env.SKIP, "u").test(id)) return;
    try { const [holds, actual] = await body(); await check(id, holds, expected, actual); }
    catch (error) { await check(id, false, expected, String(error.message).split("\n")[0].slice(0, 200)); await driver.idle().catch(() => {}); }
  };

  const settle = (ms = 1500) => page.waitForTimeout(ms);
  const loaded = async () => { await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 180000 }); await settle(8000); await driver.show("plan"); };
  const example = async () => { await page.goto(`${url}/`); await loaded(); };
  /** 🏡️ The Family House, chosen in the header's example list: the page itself starts on the Demo House. */
  let family = false;
  const house = async () => {
    await example();
    await page.getByRole("combobox").filter({ hasText: /Demo House|Demo-Haus|Family House|Einfamilienhaus/u }).first().click();
    await page.getByRole("option", { name: say("Family House", "Einfamilienhaus"), exact: true }).first().click();
    await settle(15000); await driver.show("plan"); family = true;
  };
  const demo = async () => {
    await example(); await settle(3000);
    const picture = await driver.surface("plan").screenshot();
    const blank = await page.evaluate(async (data) => { const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob()); const canvas = document.createElement("canvas"); canvas.width = image.width; canvas.height = image.height; const context = canvas.getContext("2d"); context.fillStyle = "#fff"; context.fillRect(0, 0, image.width, image.height); return canvas.toDataURL("image/png").split(",")[1]; }, picture.toString("base64"));
    await driver.fitPlan(Buffer.from(blank, "base64"), 8, 6);
  };
  /** 🧱️ Four outer walls: a 10 x 6 m house in an empty model, or, where the File menu offers no New (the published static site), the Demo House as it is, 8 x 6 m; `driver.at(x, y)` answers for its metres until a reload. */
  const small = async () => {
    await example();
    await page.locator('[id="ui.menuBar.file"]').first().click(); await settle(800);
    const fresh = await page.getByRole("menuitem", { name: /(^|\s)(New|Neu)…/u }).count();
    await page.keyboard.press("Escape");
    if (!fresh) return demo();
    await driver.boot(); await driver.drawOuterWalls(); await driver.idle();
  };
  const reload = async () => {
    await driver.reload(); await settle(4000);
    if (!family) return;
    const shown = await page.getByRole("combobox").filter({ hasText: /Demo House|Demo-Haus/u }).count();
    if (shown) throw new Error("the reload came back with the Demo House instead of the edited Family House");
  };

  /** 🍔️ The row of an action or command in the menu bar, its menu left open; throws when no menu offers it. */
  const menuRow = async (id) => {
    await page.keyboard.press("Escape");
    for (const menu of ["create", "edit", "view", "actions", "file", "tools", "window"]) {
      const button = page.locator(`[id="ui.menuBar.${menu}"]`).first();
      if (!(await button.count())) continue;
      await button.click(); await settle(300);
      const row = page.locator(`[role="menu"] [id="window-action.${id}"], [role="menu"] [id^="command."][id$=".${id}"]`).first();
      if (await row.count()) return row;
      await page.keyboard.press("Escape"); await settle(200);
    }
    throw new Error(`no menu of the menu bar offers ${id}`);
  };
  /** 🧾️ A menu entry invoked, its form filled (select by option name, text typed) and run. */
  const menu = async (id, args = {}) => {
    await (await menuRow(id)).click(); await settle(800);
    for (const [argument, value] of Object.entries(args)) {
      const input = page.locator(`[id$=".${id}.arg.${argument}.input"], [id$=".${id}-${argument}"]`).first();
      await input.click({ timeout: 8000 }); await settle(400);
      const option = page.locator(`[role="option"][data-value="${value}"]`).or(page.getByRole("option", { name: value, exact: true })).first();
      const choice = (await input.getAttribute("role")) === "combobox";
      if (choice ? await option.waitFor({ state: "visible", timeout: 3000 }).then(() => true, () => false) : await option.count()) await option.click();
      else if (choice || await page.getByRole("listbox").first().isVisible().catch(() => false)) throw new Error(`${id} offers no ${value} for ${argument}`);
      else { await page.keyboard.press("ControlOrMeta+a"); await page.keyboard.type(value); await page.keyboard.press("Tab"); }
    }
    const execute = page.locator(`[id$=".${id}.execute"], [id$=".${id}-execute"]`).first();
    if (await execute.isVisible().catch(() => false)) await execute.click();
    await settle();
  };
  const create = (en, de) => menu("createEntity", { kind: say(en, de) });

  const property = (key) => driver.node(`bim-properties.${key}`);
  const input = (key) => driver.node(`bim-properties.${key}.input`);
  const text = async (key) => { await driver.properties(); await input(key).waitFor({ state: "attached", timeout: 10000 }); return input(key).inputValue(); };
  const setText = async (key, value) => { await driver.properties(); await input(key).click(); await page.keyboard.press("ControlOrMeta+a"); if (value) await page.keyboard.type(value); else await page.keyboard.press("Backspace"); await page.keyboard.press("Tab"); await settle(3000); };
  const choose = async (key, name) => { await driver.properties(); await input(key).click(); await page.getByRole("option", { name, exact: true }).first().click(); await settle(3000); };
  const numbers = (value) => [...String(value).replace(/(\d),(\d)/gu, "$1.$2").matchAll(/-?\d+(?:\.\d+)?/gu)].map((found) => Number(found[0]));
  const ends = async () => { const value = await text("axis"), [from, to] = value.split("→").map((part) => (part ?? "").trim()); return { from, to, a: from.split(",").map(Number), b: (to ?? "").split(",").map(Number) }; };
  const count = async (kind) => (await driver.counts())[kind] ?? 0;

  /** 🌳️ Opens the outliner path of rows that begin with the labels (`""`: the first row below) and clicks the last one. */
  const openRow = async (...labels) => {
    /* The group's button shuts an open panel, so it is pressed only while no tree stands on the left. */
    const shown = () => page.evaluate(() => [...document.querySelectorAll("[role=treeitem]")].some((row) => row.getClientRects().length && row.getBoundingClientRect().left < 250));
    const panel = async () => { for (let tries = 0; tries < 3 && !(await shown()); tries += 1) { await driver.panel(driver.word("outliner"), say("Artifact", "Dokument")); await settle(1500); } };
    /* The tree is windowed: rows exist only near what is on screen, so it is wheeled through from its top as a person scrolls it, and the next label is taken below the row found last. */
    const wheel = async (turns, by) => { await page.mouse.move(120, 300); for (let turn = 0; turn < turns; turn += 1) { await page.mouse.wheel(0, by); await settle(80); } await settle(900); };
    await panel(); await wheel(25, -900);
    await page.evaluate(() => document.querySelectorAll("[data-accept-row]").forEach((row) => row.removeAttribute("data-accept-row")));
    let below = null;
    for (const [depth, label] of labels.entries()) {
      let found = null;
      for (let tries = 0; tries < 30 && !found; tries += 1) {
        found = await page.evaluate(([label, below]) => {
          const rows = [...document.querySelectorAll("[role=treeitem]")].filter((row) => row.getClientRects().length && !/bim-(properties|diagnostics|library)/u.test(`${row.id} ${row.getAttribute("data-ui-node-key")}`));
          const after = below ? rows.findIndex((row) => row.id === below) : -1;
          const row = rows.slice(after + 1).find((one) => one.innerText.trim().split("\n")[0].startsWith(label));
          if (!row) return null;
          document.querySelectorAll("[data-accept-row]").forEach((one) => one.removeAttribute("data-accept-row")); row.setAttribute("data-accept-row", "");
          return row.id || "-";
        }, [label, below]);
        if (!found) await wheel(1, 300);
      }
      if (!found) throw new Error(`the outliner shows no row "${label}" under ${labels.slice(0, depth).join(" > ")}`);
      const row = page.locator("[data-accept-row]").first();
      /* On its words: the left of a deep row is its fold arrow. */
      if (depth === labels.length - 1) await row.click({ position: { x: 150, y: 8 } });
      else if ((await row.getAttribute("aria-expanded")) === "false") { await row.focus(); await page.keyboard.press("ArrowRight"); await settle(1200); }
      below = found;
    }
    await settle();
  };
  const libraryRow = async (id, groupEn, groupDe) => {
    await driver.panel(say("Library", "Bibliothek"), say("Catalogue", "Katalog"));
    const row = driver.node(id);
    if (!(await row.isVisible().catch(() => false))) { await page.getByRole("treeitem").filter({ hasText: new RegExp(`^${say(groupEn, groupDe)}`, "u") }).first().click(); await settle(); }
    await row.click({ position: { x: 60, y: 8 } }); await settle();
  };
  const planView = async (name) => {
    await driver.show("plan");
    const measure = page.locator('[id*="bim.measure.plan.view"]:visible').first();
    if (!(await measure.count())) await driver.byId("framework.window.bimEditPlan.measures.unfold").click();
    await measure.click(); await page.getByRole("option", { name, exact: true }).first().click(); await settle(5000);
  };
  const look = async (window = "plan") => { await driver.show(window); await driver.idle(); await settle(5000); return driver.picture(window); };
  const keep = (file, data) => { const path = join(folder, file); writeFileSync(path, data); return path; };

  const download = (file, run) => driver.download(file, run);
  const importFile = async (path) => {
    await driver.chooseFile(path, async () => {
      await (await menuRow("importModel")).click(); await settle(800);
      const execute = page.locator('[id$=".importModel.execute"], [id$=".importModel-execute"]').first();
      if (await execute.isVisible().catch(() => false)) await execute.click();
    });
    await settle(15000); await driver.show("plan");
  };
  /** 🧬️ The example house exported as JSON, changed by `change`, written into the picture folder and imported through the menu. */
  const variant = async (file, change) => {
    const model = JSON.parse((await download("house.json", () => menu("exportModel", { format: "json" }))).toString("utf8"));
    change(model);
    await importFile(keep(file, JSON.stringify(model)));
  };

  /** 🚪️ Closes a panel on the left, which lies over the plan's points. */
  const closeLeft = async () => {
    for (const id of ["framework.panel.artifact", "framework.panel.catalogue"]) {
      const open = await page.evaluate(() => [...document.querySelectorAll("[role=treeitem]")].some((row) => row.getClientRects().length > 0 && row.getBoundingClientRect().left < 250));
      if (open) await page.locator(`[id="${id}"]`).first().click().catch(() => {});
      await settle(800);
    }
  };

  const tools = { closeLeft, house, menuRow, page, driver, folder, language, say, check, step, settle, example, small, reload, menu, create, property, input, text, setText, choose, numbers, ends, count, openRow, libraryRow, planView, look, keep, download, importFile, variant };
  try { await run(tools); } catch (error) { await check(`${name}-setup`, false, "the scenario can be set up", String(error.message).split("\n")[0].slice(0, 200)); }
  await check(`${name}-console`, errors.length === 0, "no console error", JSON.stringify([...new Set(errors)].slice(0, 4)));
  await check(`${name}-requests`, refused.length === 0, "no failed request", JSON.stringify([...new Set(refused)].slice(0, 4)));
  await context.close();
}
//#endregion 🔖️Session

//#region 🔖️Data
const line = (x0, y0, x1, y1) => ({ Line: { start: { x: x0, y: y0 }, end: { x: x1, y: y1 } } });
const rectangle = (width, depth) => ({ Rectangle: { width, depth } });
const curtain = (model, mullion, name = "Accept type") => {
  model.curtain_wall_types = { ...model.curtain_wall_types, "cwt-accept": { name, u_grid: { Spacing: { spacing: 1.5 } }, v_grid: { Spacing: { spacing: 1.3 } }, interior_mullion: mullion, border_mullion: mullion, panel: "Glass", panel_material: "m-glass", mullion_material: "m-steel", visible_transmittance: 0.65 } };
  model.curtain_walls = { ...model.curtain_walls, "cu-accept": { storey: "st-ground", curtain_wall_type: "cwt-accept", axis: line(0, -8, 6, -8), base_offset: 0, top: { StoreyTop: { offset: 0 } }, name: "Accept curtain", phase: "New" } };
};
const heaFamily = (model) => {
  model.families["fam-accept"] = { name: "HEA 300", category: "Profile" };
  model.family_solids["fs-accept"] = { family: "fam-accept", name: "Section", shape: { Extrusion: { profile: { IShape: { width: "b", depth: "h", web: "tw", flange: "tf" } }, base: "0 m", height: "1 m" } }, material: "\"m-steel\"", visible: "true", offset: { x: "0 m", y: "0 m", z: "0 m" } };
  for (const [name, value] of [["h", "290 mm"], ["b", "300 mm"], ["tw", "8.5 mm"], ["tf", "14 mm"]]) model.family_parameters[`fam-accept.${name}`] = { family: "fam-accept", name, kind: "Length", value };
};
const storeyPath = (group, name) => ["Plot Bern", "Family House", "Ground Floor", group, name];
//#endregion 🔖️Data

//#region 🔖️Section box oracle
const BOXED = new Set(["wall", "column", "beam", "slab", "stair", "ceiling", "roof", "ramp"]);
/** 🧊️ The elements of a glTF binary export by id, with their world box read from the file itself (Y-up back to `x` east, `y` north, `z` up). */
const elementsOf = (bytes) => {
  const scene = JSON.parse(bytes.subarray(20, 20 + bytes.readUInt32LE(12)).toString("utf8")), found = new Map();
  const turn = ([x, y, z, w], [a, b, c]) => { const u = 2 * (y * c - z * b), v = 2 * (z * a - x * c), t = 2 * (x * b - y * a); return [a + w * u + y * t - z * v, b + w * v + z * u - x * t, c + w * t + x * v - y * u]; };
  const walk = (index, place) => {
    const node = scene.nodes[index], here = (point) => place(turn(node.rotation ?? [0, 0, 0, 1], point).map((value, axis) => value + (node.translation?.[axis] ?? 0)));
    if (node.mesh !== undefined && node.extras?.id) {
      const low = [Infinity, Infinity, Infinity], high = [-Infinity, -Infinity, -Infinity];
      for (const primitive of scene.meshes[node.mesh].primitives) {
        const { min, max } = scene.accessors[primitive.attributes.POSITION];
        for (let corner = 0; corner < 8; corner += 1) {
          const [gx, gy, gz] = here([0, 1, 2].map((axis) => (corner & (1 << axis) ? max[axis] : min[axis])));
          [gx, -gz, gy].forEach((value, axis) => { low[axis] = Math.min(low[axis], value); high[axis] = Math.max(high[axis], value); });
        }
      }
      found.set(node.extras.id, { kind: node.extras.kind, storey: node.extras.storey, low, high, centre: low.map((value, axis) => (value + high[axis]) / 2), size: low.map((value, axis) => high[axis] - value) });
    }
    for (const child of node.children ?? []) walk(child, here);
  };
  for (const root of scene.scenes[scene.scene ?? 0].nodes) walk(root, (point) => point);
  return found;
};
/** 🗜️ A zip of stored entries, enough for a BCF container. */
const zip = (files) => {
  const parts = [], index = []; let offset = 0;
  for (const [name, text] of files) {
    const data = Buffer.from(text), label = Buffer.from(name), local = Buffer.alloc(30), entry = Buffer.alloc(46), sum = Bun.hash.crc32(data) >>> 0;
    local.writeUInt32LE(0x04034b50, 0); local.writeUInt16LE(20, 4); local.writeUInt32LE(sum, 14); local.writeUInt32LE(data.length, 18); local.writeUInt32LE(data.length, 22); local.writeUInt16LE(label.length, 26);
    entry.writeUInt32LE(0x02014b50, 0); entry.writeUInt16LE(20, 4); entry.writeUInt16LE(20, 6); entry.writeUInt32LE(sum, 16); entry.writeUInt32LE(data.length, 20); entry.writeUInt32LE(data.length, 24); entry.writeUInt16LE(label.length, 28); entry.writeUInt32LE(offset, 42);
    parts.push(local, label, data); index.push(entry, label); offset += 30 + label.length + data.length;
  }
  const directory = Buffer.concat(index), end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0); end.writeUInt16LE(files.length, 8); end.writeUInt16LE(files.length, 10); end.writeUInt32LE(directory.length, 12); end.writeUInt32LE(offset, 16);
  return Buffer.concat([...parts, directory, end]);
};
const BOX_TITLE = "Accept half box";
/** 📦️ A BCF 2.1 file with one issue whose viewpoint clips to the box from `low` to `high` (world metres). */
const bcfOf = (low, high) => {
  const topic = "9a1c0d52-6f0b-4a57-9f57-0c1e2d3a4b5c", view = "1b2c3d4e-5f60-4718-9a0b-1c2d3e4f5a6b";
  const triple = (name, [x, y, z]) => `<${name}><X>${x}</X><Y>${y}</Y><Z>${z}</Z></${name}>`;
  const centre = low.map((value, axis) => (value + high[axis]) / 2);
  const planes = [0, 1, 2].flatMap((axis) => [[low, -1], [high, 1]].map(([bound, sign]) => `<ClippingPlane>${triple("Location", centre.map((value, other) => (other === axis ? bound[axis] : value)))}${triple("Direction", [0, 1, 2].map((other) => (other === axis ? sign : 0)))}</ClippingPlane>`)).join("");
  return zip([
    ["bcf.version", `<?xml version="1.0" encoding="UTF-8"?><Version VersionId="2.1"><DetailedVersion>2.1</DetailedVersion></Version>`],
    [`${topic}/markup.bcf`, `<?xml version="1.0" encoding="UTF-8"?><Markup><Header/><Topic Guid="${topic}" TopicStatus="Open"><Title>${BOX_TITLE}</Title><Priority>Normal</Priority><CreationDate>2026-12-24T08:00:00Z</CreationDate><CreationAuthor>acceptance</CreationAuthor></Topic><Viewpoints Guid="${view}"><Viewpoint>${view}.bcfv</Viewpoint></Viewpoints></Markup>`],
    [`${topic}/${view}.bcfv`, `<?xml version="1.0" encoding="UTF-8"?><VisualizationInfo Guid="${view}"><PerspectiveCamera>${triple("CameraViewPoint", [centre[0] - 20, centre[1] - 20, centre[2] + 20])}${triple("CameraDirection", [0.577, 0.577, -0.577])}${triple("CameraUpVector", [0.408, 0.408, 0.816])}<FieldOfView>60</FieldOfView></PerspectiveCamera><ClippingPlanes>${planes}</ClippingPlanes></VisualizationInfo>`],
  ]);
};
//#endregion 🔖️Section box oracle

//#region 🔖️Scenarios
const SCENARIOS = {
  /** 📦️ The placement fault (`section-box-placement-1224` and the 3D picking, drawing, dragging, preview and working plane beside it): building coordinates and world coordinates taken for each other.
   * One small model in a building with origin, rotation and site elevation. Coordinates typed and drawn in the plan are right in both versions and serve as the reference. */
  async placement(t) {
    const { driver, page, step, settle } = t;
    await t.small();
    await t.openRow(""); await t.setText("elevation", "542");
    await t.openRow("", ""); await t.setText("origin", "6, 9"); await t.setText("rotation", "30"); await settle(5000);
    const fits = (found, wanted, tolerance = 0.15) => found.length === wanted.length && found.every((value, index) => Math.abs(value - wanted[index]) <= tolerance);
    const project = async (name) => {
      await driver.show("world");
      const measure = page.locator('[id*="bim.measure.world.projection"]:visible').first();
      if (!(await measure.count())) await driver.byId("framework.window.bimEditWorld.measures.unfold").click();
      await measure.click(); await page.getByRole("option", { name, exact: true }).first().click(); await settle(6000);
    };
    const column = async (x, y) => { await driver.focus("plan"); await driver.arm("c"); await driver.enter(`${x},${y}`); await driver.idle(); await settle(3000); };
    /** 🔲️ Where two pictures of a window differ, in shares of its size, the toolbars at top and bottom left out. */
    const changedBox = (before, after) => page.evaluate(async ([first, second]) => {
      const pixels = async (data) => { const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob()); const canvas = new OffscreenCanvas(image.width, image.height).getContext("2d"); canvas.drawImage(image, 0, 0); return canvas.getImageData(0, 0, image.width, image.height); };
      const [a, b] = [await pixels(first), await pixels(second)];
      let left = Infinity, top = Infinity, right = -1, bottom = -1;
      for (let y = Math.ceil(b.height * 0.12); y < b.height * 0.92; y += 1) for (let x = 4; x < b.width - 4; x += 1) {
        const i = (y * b.width + x) * 4;
        if (Math.abs(a.data[i] - b.data[i]) + Math.abs(a.data[i + 1] - b.data[i + 1]) + Math.abs(a.data[i + 2] - b.data[i + 2]) < 96) continue;
        left = Math.min(left, x); right = Math.max(right, x); top = Math.min(top, y); bottom = Math.max(bottom, y);
      }
      return right < 0 ? null : { left: left / b.width, top: top / b.height, width: (right - left) / b.width, height: (bottom - top) / b.height };
    }, [before.toString("base64"), after.toString("base64")]);
    /** 🔍️ The page point and box of what `run` added to the 3D window. */
    const appeared = async (run) => {
      await driver.focus("world"); const before = await t.look("world"); await run(); await settle(3000);
      const box = await changedBox(before, await t.look("world"));
      if (!box) throw new Error("nothing appeared in the 3D window");
      const [left, top] = await driver.within("world", box.left, box.top), [right, bottom] = await driver.within("world", box.left + box.width, box.top + box.height);
      return { x: (left + right) / 2, y: (top + bottom) / 2, left, top, right, bottom };
    };
    /* The camera is the one the 3D canvas draws with, the building's place the one the IFC export states: nothing about the projection is assumed (`Orthographic` is a tilted view). */
    const exportedHouse = async (name) => readHouse((await t.download(name, () => driver.action("plan", "exportModel", { format: "ifc4" }))).toString("utf8"));
    let stand = null;
    const camera = async () => {
      const [x, y] = await driver.within("world", 0.5, 0.5);
      const found = await page.evaluate(([x, y]) => { const canvas = [...document.querySelectorAll("canvas")].find((one) => { const b = one.getBoundingClientRect(); return one.semioCamera && b.left <= x && x <= b.right && b.top <= y && y <= b.bottom; }); if (!canvas) return null; const b = canvas.getBoundingClientRect(); return { ...canvas.semioCamera, box: { x: b.left, y: b.top, width: b.width, height: b.height } }; }, [x, y]);
      if (!found) throw new Error("the camera of the 3D window was not read");
      return found;
    };
    const screen = async (x, y, up = 0) => { const held = await camera(); const pixel = toPixel(held, held.box, [...placed(stand.building, [x, y]), stand.floor + up]); if (!pixel) throw new Error(`the 3D camera has ${x}, ${y} behind it`); return pixel; };
    await step("placement-3d-calibrated", "three columns typed in the plan appear in the 3D view where the camera puts them (top and axis, ±8 px; the near wall hides their feet)", async () => {
      const house = await exportedHouse("placed.ifc"), storey = Object.values(house.storeys).sort((a, b) => a.elevation - b.elevation).find((one) => one.elevation > -1e-6), building = house.buildings[storey.building];
      stand = { building, floor: house.siteElevation + building.elevation + storey.elevation };
      await project(t.say("Orthographic", "Orthografisch"));
      const off = [];
      for (const [x, y] of [[3, 3], [7, 3], [3, 5]]) { const found = await appeared(() => column(x, y)), wanted = await screen(x, y, 3); off.push(Math.round(Math.hypot(found.x - wanted[0], found.top - wanted[1]))); t.keep(`column-${x}-${y}.png`, await driver.picture("world")); }
      return [off.every((value) => value <= 8), `off ${off} px, building ${JSON.stringify(building)}, floor ${stand.floor}`];
    });
    const need = () => { if (!stand) throw new Error("the building's place was not read"); };
    /** ↩️ Takes back what a step stored, only if it stored something: a stray element far off would reframe the view and fail the next step for the wrong reason. */
    const takeBack = async (kind, count) => { if ((await t.count(kind)) > count) { await driver.show("plan"); await driver.undo(1); await settle(3000); } };
    const press = async (x, y) => { const at = await screen(x, y); await page.mouse.move(...at, { steps: 4 }); await settle(500); await page.mouse.click(...at); await settle(1500); };
    /* The camera looks along `-row 2` of its view matrix; the outer face of the wall turned most towards it has nothing in front. */
    const faced = async () => {
      const view = (await camera()).view, forward = [-view[2], -view[6]], turn = stand.building.rotation;
      const world = ([x, y]) => [x * Math.cos(turn) - y * Math.sin(turn), x * Math.sin(turn) + y * Math.cos(turn)];
      return [{ middle: [4, 0], out: [0, -1] }, { middle: [4, 6], out: [0, 1] }, { middle: [8, 3], out: [1, 0] }, { middle: [0, 3], out: [-1, 0] }].map((wall) => ({ ...wall, towards: -(world(wall.out)[0] * forward[0] + world(wall.out)[1] * forward[1]) })).sort((a, b) => b.towards - a.towards)[0];
    };
    for (const [projection, german] of [["Perspective", "Perspektive"], ["Orthographic", "Orthografisch"]]) for (const [key, kind, up] of [["d", "door", 1.0], ["n", "window", 1.5]]) {
      const id = `placement-face-${kind}-${projection.toLowerCase()}`;
      if (component === "1223f") { console.log(`${t.language} NOT JUDGED ${id}: a click on a wall face places nothing in ${component}`); continue; }
      await step(id, `one ${kind} where the wall face was clicked (±0.15 m along the wall)`, async () => {
        need(); await project(t.say(projection, german)); await driver.focus("world"); await driver.arm(key, "world");
        const wall = await faced(), at = await screen(wall.middle[0] + 0.15 * wall.out[0], wall.middle[1] + 0.15 * wall.out[1], up);
        await page.mouse.move(...at, { steps: 4 }); await settle(500); await page.mouse.click(...at); await settle(1800); await driver.idle(); await settle(3000);
        const exported = [...elementsOf(await t.download(`face-${kind}-${projection}.glb`, () => driver.action("world", "exportModel", { format: "glb" }))).values()].filter((row) => row.kind === kind).map((row) => unplaced(stand.building, row.centre.slice(0, 2)));
        const model = JSON.parse((await t.download(`face-${kind}-${projection}.json`, () => driver.action("plan", "exportModel", { format: "json" }))).toString("utf8"));
        const made = Object.values(model.openings ?? {}).filter((one) => kind.toLowerCase() === Object.keys(one.kind)[0].toLowerCase()).map((one) => { const { start, end } = model.walls[one.host].axis.Line, length = Math.hypot(end.x - start.x, end.y - start.y); return [start.x + ((end.x - start.x) * one.offset) / length, start.y + ((end.y - start.y) * one.offset) / length]; });
        if (made.length) { await driver.focus("world"); await driver.undo(made.length); await settle(3000); }
        const along = wall.out[0] ? 1 : 0;
        return [made.length === 1 && exported.length === 1 && Math.abs(made[0][along] - wall.middle[along]) <= 0.15, `wall at ${wall.middle}, clicked at ${at.map(Math.round)}, made at ${JSON.stringify(made.map((point) => point.map((value) => Math.round(value * 100) / 100)))}, in the glTF export ${exported.length}`];
      });
    }
    await project(t.say("Orthographic", "Orthografisch"));
    const stored = async () => JSON.parse((await t.download("stored.json", () => driver.action("plan", "exportModel", { format: "json" }))).toString("utf8"));
    await step("placement-3d-draw-wall", "two clicks in 3D at plan 2, 1.5 and 8, 1.5 store that wall (±0.15 m, read from the IFC export)", async () => {
      need(); const before = await exportedHouse("wall-before.ifc");
      await driver.focus("world"); await driver.arm("w", "world"); await press(2, 1.5); await press(8, 1.5); await driver.idle(); await settle(3000);
      const drawn = Object.entries((await exportedHouse("wall-after.ifc")).walls).filter(([id]) => !before.walls[id]).map(([, wall]) => wall.axis?.flat().map((value) => Math.round(value * 100) / 100));
      if (drawn.length) { await driver.focus("world"); await driver.undo(drawn.length); await settle(3000); }
      return [drawn.length === 1 && fits(drawn[0], [2, 1.5, 8, 1.5]), `new walls ${JSON.stringify(drawn)}`];
    });
    await step("placement-3d-pick-door", "the door tool clicked in 3D on the south wall at 5, 0 makes one opening at offset 5 (±0.2 m)", async () => {
      need(); await driver.focus("world"); await driver.arm("d", "world"); await press(5, 0); await settle(3000);
      const openings = Object.values((await stored()).openings ?? {}), offset = String(openings[0]?.offset ?? "none"), doors = openings.length;
      await takeBack("opening", 0);
      return [doors === 1 && Math.abs(Number(offset.replace(",", ".")) - 5) <= 0.2, `${doors} openings, offset ${offset}`];
    });
    await step("placement-3d-preview-mark", "a point typed in 3D is marked at its place in the 3D view", async () => {
      need(); await driver.focus("world"); await driver.arm("w", "world");
      await driver.byId("framework.window.bimEditWorld.search.toggle").click(); await settle(800);
      const [x, y] = await screen(12, 2), clip = { x: x - 40, y: y - 40, width: 80, height: 80 }, before = await page.screenshot({ clip });
      await driver.enter("12,2", "world"); await settle(3000);
      const after = await page.screenshot({ clip }); await driver.idle();
      const changed = !(await driver.same(before, after));
      return [changed, `picture around the point changed ${changed}`];
    });
    await step("placement-3d-move-column", "the column at 7, 3 moved by two clicks in 3D to 7, 4.5 is stored there (±0.15 m)", async () => {
      need(); await driver.focus("world"); await driver.press("v"); await page.mouse.click(...(await screen(7, 3, 2.6))); await settle(1500); await driver.press("e"); await press(7, 3); await press(7, 4.5); await settle(3000);
      await driver.idle(); const columns = Object.values((await stored()).columns ?? {}), moved = columns.find((one) => Math.abs(one.position.x - 7) < 1), position = moved ? `${moved.position.x}, ${moved.position.y}` : JSON.stringify(columns.map((one) => one.position));
      if (!fits(t.numbers(position), [7, 3], 0.001)) { await driver.undo(1); await settle(3000); }
      return [fits(t.numbers(position), [7, 4.5]), `stored ${position}`];
    });
    await step("placement-3d-working-plane", "in perspective a column clicked on the floor stands under the click", async () => {
      await project(t.say("Perspective", "Perspektive"));
      const at = await driver.within("world", 0.5, 0.55), columns = await t.count("column");
      const found = await appeared(async () => { await driver.focus("world"); await driver.arm("c", "world"); await page.mouse.move(...at, { steps: 4 }); await settle(500); await page.mouse.click(...at); await settle(1500); await driver.idle(); });
      const made = Object.values((await stored()).columns ?? {}).find((one) => ![[3, 3], [7, 3], [3, 5]].some(([x, y]) => Math.hypot(one.position.x - x, one.position.y - y) < 0.3) && Math.hypot(one.position.x - 7, one.position.y - 4.5) > 0.3);
      await takeBack("column", columns);
      const foot = made ? await screen(made.position.x, made.position.y) : null;
      /* The near wall hides the column's foot, so where it stands is read from the model and put through the camera. */
      const off = foot ? [Math.abs(foot[0] - at[0]), Math.abs(foot[1] - at[1])] : [Infinity, Infinity];
      return [off[0] <= 20 && off[1] <= 10 && Math.abs(found.x - at[0]) <= 20, `clicked ${at.map(Math.round)}, stored foot at ${foot?.map(Math.round)}, seen column from ${Math.round(found.left)},${Math.round(found.top)} to ${Math.round(found.right)},${Math.round(found.bottom)}`];
    });
    await step("placement-3d-drag-column-top", "dragging a column's top up in 3D raises its height and leaves its position", async () => {
      await driver.show("world");
      const found = await appeared(() => column(5, 3));
      await driver.focus("world"); await driver.press("v"); await page.mouse.click(found.x, found.y); await settle(2000);
      await driver.properties();
      const before = [await driver.inferred("height"), await t.text("position")];
      await driver.drag([found.x, found.top + 5], [found.x, found.top - 80]); await settle(3000);
      const after = [await driver.inferred("height"), await t.text("position")]; await driver.idle();
      return [after[0] > before[0] + 0.2 && after[1] === before[1], `height ${before[0]} → ${after[0]}, position ${before[1]} → ${after[1]}`];
    });
    const invoke = async (id) => { try { await (await t.menuRow(id)).click(); await settle(800); } catch { await driver.command(id); } };
    let exported = 0;
    const model = async () => elementsOf(await t.download(`model-${(exported += 1)}.glb`, () => driver.action("world", "exportModel", { format: "glb" })));
        const selectAll = async () => { await driver.focus("world"); await driver.press("ControlOrMeta+a"); await settle(3000); };
    const undo = async () => { await driver.focus("world"); await driver.undo(1); await settle(5000); };
    const shift = (a, b) => Math.hypot(...a.centre.map((value, axis) => value - b.centre[axis]));
    let base = null, lowest = "", visible = [], hidden = [], near = [];
    await step("section-box-setup", "the placed building again; a box that leaves part of the lowest storey's elements entirely outside", async () => {
      /* A column far off the house, so that in either angle unit of the rotation one element stands clear of the rest along x. */
      await column(3, 20); base = await model();
      const placed = [...base].filter(([, row]) => BOXED.has(row.kind));
      lowest = placed.reduce((low, [, row]) => (row.low[2] < low.low[2] ? row : low), placed[0][1]).storey;
      const starts = placed.filter(([, row]) => row.storey === lowest).map(([, row]) => row.low[0]).sort((a, b) => a - b);
      const [gap, split] = starts.slice(1).reduce((best, value, index) => (value - starts[index] > best[0] ? [value - starts[index], (value + starts[index]) / 2] : best), [0, 0]);
      const rows = placed.filter(([, row]) => row.storey === lowest);
      visible = rows.filter(([, row]) => row.low[0] < split - 0.5).map(([id]) => id);
      hidden = rows.filter(([, row]) => row.low[0] > split + 0.5).map(([id]) => id);
      near = rows.map(([id]) => id).filter((id) => !visible.includes(id) && !hidden.includes(id));
      const all = [...base.values()], bottom = Math.min(...all.map((row) => row.low[2])) - 1, top = Math.max(...all.map((row) => row.high[2])) + 1;
      const file = t.keep("half.bcf", bcfOf([Math.min(...all.map((row) => row.low[0])) - 1, Math.min(...all.map((row) => row.low[1])) - 1, bottom], [split, Math.max(...all.map((row) => row.high[1])) + 1, top]));
      await driver.chooseFile(file, () => invoke("importIssues")); await settle(10000);
      await driver.focus("world"); const whole = await driver.picture("world");
      await driver.panel(t.say("Issues", "Hinweise"), t.say("Inspection", "Inspektion"));
      const rowsShown = page.getByRole("treeitem"), labels = (await rowsShown.allInnerTexts()).map((label) => label.trim()), issue = labels.findIndex((label) => label.startsWith(BOX_TITLE));
      if (issue < 0) throw new Error("the Issues panel shows no imported issue");
      if ((await rowsShown.nth(issue).getAttribute("aria-expanded")) === "false") { await rowsShown.nth(issue).focus(); await driver.press("ArrowRight"); await settle(800); }
      await page.getByText(t.say("Restore the viewpoint", "Blickpunkt wiederherstellen"), { exact: true }).last().click(); await settle(8000);
      const cut = await driver.picture("world"); t.keep("box.png", cut);
      return [gap > 1.2 && visible.length > 0 && hidden.length > 0 && base.get(visible[0]).high[2] > 500, `picture changed ${!(await driver.same(whole, cut))} (a hidden element may stand outside the view), storey ${lowest}, split x ${split.toFixed(2)}, visible [${visible}], hidden [${hidden}], not asserted [${near}], world z from ${bottom.toFixed(1)}`];
    });
    const others = () => [...base].filter(([, row]) => BOXED.has(row.kind) && row.storey !== lowest).map(([id]) => id);
    const exactly = (affected) => {
      const missed = visible.filter((id) => !affected.includes(id)), wrong = [...hidden, ...others()].filter((id) => affected.includes(id));
      return [visible.length > 0 && missed.length === 0 && wrong.length === 0, `affected [${affected}], visible missed [${missed}], hidden affected [${wrong}]`];
    };
    const restored = (now) => [...base].every(([id, row]) => now.has(id) && shift(row, now.get(id)) < 0.01) && now.size === base.size;
    /* One undo only when something changed: after an operation that reached nothing, Mod+Z would take back the setup instead. */
    const back = async (after) => { if (!restored(after)) await undo(); };
    await step("section-box-select-all-delete", "select all + Delete removes every visible element of the storey and no hidden one", async () => {
      await selectAll(); await driver.press("Delete"); await settle(8000);
      const after = await model();
      return exactly([...base.keys()].filter((id) => !after.has(id) && BOXED.has(base.get(id).kind)));
    });
    await step("section-box-undo", "one undo brings back exactly the ids and places of before", async () => {
      await back(await model()); const now = await model();
      return [restored(now), `${now.size} elements, ${base.size} before`];
    });
    await step("section-box-copy", "select all + Mod+D copies every visible element and no hidden one", async () => {
      await selectAll(); await driver.press("ControlOrMeta+d"); await settle(8000);
      const after = await model(), copies = [...after].filter(([id, row]) => !base.has(id) && BOXED.has(row.kind)).map(([, row]) => row);
      const alike = (a, b) => a.kind === b.kind && a.size.every((value, axis) => Math.abs(value - b.size[axis]) < 0.2);
      const offsets = copies.map((copy) => [...base.values()].filter((row) => alike(row, copy)).map((row) => copy.centre.map((value, axis) => (value - row.centre[axis]).toFixed(1)).join(",")));
      const tally = new Map(); for (const list of offsets) for (const offset of new Set(list)) tally.set(offset, (tally.get(offset) ?? 0) + 1);
      const far = (offset) => Math.hypot(...offset.split(",").map(Number)), offset = [...tally].sort((a, b) => b[1] - a[1] || far(a[0]) - far(b[0]))[0]?.[0].split(",").map(Number);
      const origins = copies.flatMap((copy) => [...base].filter(([, row]) => offset && alike(row, copy) && copy.centre.every((value, axis) => Math.abs(value - row.centre[axis] - offset[axis]) < 0.2)).map(([id]) => id));
      await back(after);
      const [holds, actual] = exactly(origins);
      return [holds && restored(await model()), `${copies.length} copies, offset ${offset}, ${actual}`];
    });
    await step("section-box-move", "select all + Move by 3 m moves every visible element and no hidden one; undo restores", async () => {
      await selectAll(); await driver.press("e"); await driver.enter("0,0", "world"); await driver.enter("0,3", "world"); await settle(8000);
      const after = await model(), moved = [...base].filter(([id, row]) => BOXED.has(row.kind) && after.has(id) && shift(row, after.get(id)) > 1.5).map(([id]) => id);
      await back(after);
      /* Joins stay closed: a hidden wall whose two ends both meet visible walls follows them (decided 2026-12-28), so it has to move too. */
      const ends = (row) => { const along = row.size[0] > row.size[1] ? 0 : 1; return [row.low, row.high].map((corner, at) => [0, 1].map((axis) => (axis === along ? corner[axis] + (at ? -0.1 : 0.1) : row.centre[axis]))); };
      const meets = (point) => visible.some((id) => { const row = base.get(id); return row.kind === "wall" && [0, 1].every((axis) => point[axis] >= row.low[axis] - 0.15 && point[axis] <= row.high[axis] + 0.15); });
      const followers = hidden.filter((id) => base.get(id).kind === "wall" && ends(base.get(id)).every(meets));
      const missed = [...visible, ...followers].filter((id) => !moved.includes(id)), wrong = [...hidden, ...others()].filter((id) => !followers.includes(id) && moved.includes(id));
      return [visible.length > 0 && missed.length === 0 && wrong.length === 0 && restored(await model()), `affected [${moved}], joined hidden followers [${followers}], missed [${missed}], hidden affected [${wrong}]`];
    });
  },

  async keyboard(t) {
    const { driver, page, step, settle } = t;
    await driver.boot();
    const surface = driver.surface("plan"), said = () => page.locator("[data-semio-announcer]").first().textContent().then((value) => value ?? "");
    const keys = async (...list) => { await surface.focus(); for (const key of list) { await page.keyboard.press(key); await settle(250); } await settle(1500); };
    /* Nothing between the three drawings may press Escape or click: the cursor has to stay where the last wall ended. So all keys come first and the model is read once, from its JSON export. */
    await keys("w", "ArrowRight", "Shift+ArrowRight", "Shift+ArrowDown", "Enter", "Shift+ArrowRight", "Shift+ArrowRight", "Shift+ArrowRight", "Enter", "Enter");
    await keys("Alt+ArrowRight");
    const spoken = await said();
    await keys("Enter", "Shift+ArrowUp", "Shift+ArrowUp", "Enter", "Enter");
    await keys("d", "Shift+ArrowDown", "Shift+ArrowDown", "Shift+ArrowLeft", "Shift+ArrowLeft", "Enter");
    await page.screenshot({ path: join(t.folder, "keys.png") });
    let model = null;
    const read = async () => (model ??= JSON.parse((await t.download("keyboard.json", () => driver.action("plan", "exportModel", { format: "json" }))).toString("utf8")));
    const walls = async () => Object.entries((await read()).walls ?? {}).sort(([a], [b]) => a.localeCompare(b, "en", { numeric: true })).map(([, wall]) => { const { start, end } = wall.axis.Line; return { from: `${start.x}, ${start.y}`, to: `${end.x}, ${end.y}`, a: [start.x, start.y], b: [end.x, end.y] }; });
    await step("keyboard-wall", "one wall with a non-zero length drawn by keys alone", async () => {
      const [first] = await walls();
      if (!first) throw new Error("no wall was stored");
      return [first.from !== first.to, `axis ${first.from} → ${first.to}`];
    });
    await step("keyboard-snap", "from 1/10 step beside it the second wall starts exactly at the end of the first, the endpoint announced", async () => {
      const [first, second] = await walls();
      if (!second) throw new Error("there is no second wall");
      return [second.from === first.to && second.to !== second.from && spoken.includes(driver.word("endpoint")), `start ${second.from} against end ${first.to}, announced "${spoken}"`];
    });
    await step("keyboard-door", "one door and two walls; the door's offset is the first wall's length minus one cursor step", async () => {
      const [first, second] = await walls(), openings = Object.values((await read()).openings ?? {});
      if (!second) throw new Error("there is no second wall");
      const offset = Number(openings[0]?.offset), length = first.b[0] - first.a[0], stride = Math.abs(second.b[1] - second.a[1]) / 2;
      const count = (await walls()).length;
      return [count === 2 && openings.length === 1 && Math.abs(offset - (length - stride)) < 0.002, `${count} walls, ${openings.length} openings, offset ${offset}, length ${length}, step ${stride}`];
    });
  },

  async selection(t) {
    const { driver, page, step, settle } = t;
    await t.house(); await driver.properties(); await driver.panel(driver.word("outliner"), t.say("Artifact", "Dokument"));
    const away = async () => { await page.mouse.move(120, 300); for (let turn = 0; turn < 25; turn += 1) { await page.mouse.wheel(0, -900); await settle(80); } await settle(900); };
    const shown = () => page.evaluate(() => [...document.querySelectorAll('[role=treeitem][aria-selected="true"]')].some((row) => { const box = row.getBoundingClientRect(), hit = document.elementFromPoint(box.x + Math.min(box.width / 2, 80), box.y + Math.min(box.height / 2, 12)); return hit !== null && (row.contains(hit) || hit.contains(row)); }));
    for (const window of ["plan", "world"]) await step(`selection-${window}-scrolls`, "3 different elements picked there, each with its outliner row selected and in view", async () => {
      await driver.show(window);
      const seen = new Map();
      for (const fy of [0.6, 0.5, 0.7, 0.4]) for (const fx of [0.3, 0.45, 0.6, 0.38, 0.52, 0.68]) {
        if (seen.size >= 3) break;
        await driver.idle(); await away();
        await page.mouse.click(...(await driver.within(window, fx, fy))); await settle(1500);
        await driver.properties(); await driver.panel(driver.word("outliner"), t.say("Artifact", "Dokument"));
        /* With nothing picked the panel shows the project, whose name is no element. */
        const field = t.input("name"), project = await page.locator('[id*="/bim-properties.summary."]').count(), name = !project && (await field.count()) ? await field.inputValue() : "";
        if (name && !seen.has(name)) seen.set(name, await shown());
      }
      return [seen.size >= 3 && [...seen.values()].every(Boolean), JSON.stringify([...seen])];
    });
  },

  async site(t) {
    const { driver, step, settle, menu, create } = t;
    await t.small();
    const click = async (...points) => { for (const [x, y] of points) { await driver.page.mouse.click(...driver.at(x, y)); await settle(700); } await settle(2500); };
    const grows = (id, kind, body, window) => step(id, `${kind} count +1${window ? ` and the ${window} window changes` : ""}`, async () => {
      const picture = window ? await t.look(window) : null;
      const before = await t.count(kind); await driver.show("plan"); await t.closeLeft(); await body();
      const after = await t.count(kind), changed = window ? !(await driver.same(picture, await t.look(window))) : true;
      await driver.show("plan");
      return [after === before + 1 && changed, `${before} → ${after}${window ? `, changed ${changed}` : ""}`];
    });
    await grows("foundation", "foundation", async () => { /* A library kind is no choice of Create Entity: the Library has its "add" row. */ await driver.panel(t.say("Library", "Bibliothek"), t.say("Catalogue", "Katalog")); await driver.node("bim-library.add.foundation-type").click(); await settle(3000); await driver.idle(); await menu("armFoundation"); await click([5, 0]); }, "world");
    await grows("terrain", "terrain", () => create("Terrain", "Gelände"), "world");
    await step("terrain-point", "the terrain has 5 survey points after one click (4 before)", async () => {
      await driver.idle(); await menu("armTerrainPoint"); await click([3, -2]); await driver.idle();
      await t.openRow(t.say("Terrains", "Gelände"), "");
      await driver.properties();
      const value = (await t.property("point_count").innerText()).split("\n").at(-1);
      return [value.trim() === "5", value];
    });
    await grows("building-pad", "building-pad", async () => { await driver.idle(); await menu("armBuildingPad"); await driver.drag(driver.at(1, 1), driver.at(4, 4)); });
    await grows("scope-box", "scope-box", async () => { await driver.idle(); await menu("armScopeBox"); await driver.drag(driver.at(1, 1), driver.at(9, 5)); }, "plan");
    await grows("revision-cloud", "revision-cloud", async () => { await driver.idle(); await menu("armRevisionCloud"); await driver.drag(driver.at(5, 1), driver.at(8, 4)); }, "plan");
  },

  async annotations(t) {
    const { driver, step, settle, menu } = t;
    await t.small();
    await driver.arm("a"); for (const value of ["2, 2", "6, 2", "4, 3.5"]) await driver.enter(value); await driver.idle();
    await menu("armSlabWalls"); await driver.page.mouse.click(...driver.at(8, 4)); await settle(3000); await driver.idle();
    const kinds = [
      ["dimension-angle", "armDimensionAngle", "dimension", [[5, 0.15], [0.15, 3], [2, 2]]],
      ["dimension-radius", "armDimensionRadius", "dimension", [[4, 3.5], [4, 2.8]]],
      ["dimension-diameter", "armDimensionDiameter", "dimension", [[4, 3.5], [5, 2.5]]],
      ["spot-elevation", "armSpotElevation", "spot", [[8, 2], [8.6, 2.6]]],
      ["spot-coordinate", "armSpotCoordinate", "spot", [[1, 4], [1.6, 4.6]]],
      ["spot-slope", "armSpotSlope", "spot", [[8, 4], [8.6, 4.6]]],
      ["detail-line", "armDetailLine", "detail", [[1, 1], [3, 1]], "Enter"],
      ["hatch-filled-region", "armDetailRegion", "detail", [[6.5, 1], [9, 1], [9, 2.5], [6.5, 1]]],
      ["insulation", "armInsulation", "detail", [[1, 5], [4, 5]]],
      ["break-line", "armBreakLine", "detail", [[6, 5], [9, 5]]],
      ["callout", "armCallout", "view", [[7, 3], [9, 5]]],
    ];
    for (const [id, action, kind, points, finish] of kinds) await step(id, `${kind} count +1 and the plan changes`, async () => {
      const before = await t.count(kind), picture = await t.look();
      await menu(action);
      for (const [x, y] of points) { await driver.page.mouse.click(...driver.at(x, y)); await settle(800); }
      if (finish) await driver.press(finish);
      await settle(3000);
      const after = await t.count(kind), changed = !(await driver.same(picture, await t.look(), 24));
      return [after === before + 1 && changed, `${before} → ${after}, changed ${changed}`];
    });
    await step("hatch-cut-material", "the plan changes when the wall material's category changes (its cut hatch follows)", async () => {
      const picture = await t.look();
      await driver.panel(t.say("Library", "Bibliothek"), t.say("Catalogue", "Katalog"));
      /* A group's heading is no tree row; its materials are the rows with a material's id. */
      const material = driver.page.locator('[role=treeitem][id^="panel:bim.panel.library/m"]').first();
      if (!(await material.count())) throw new Error("the library shows no material");
      await material.scrollIntoViewIfNeeded(); await material.click({ position: { x: 60, y: 8 } }); await settle();
      const old = await t.text("category"), next = /Insulation|Dämm/u.test(old) ? "Concrete" : "Insulation";
      await t.setText("category", next);
      const changed = !(await driver.same(picture, await t.look(), 24));
      return [changed, `category ${old} → ${next}, plan changed ${changed}`];
    });
    await step("section-view-drawn", "view count +1 and the section window shows a drawing", async () => {
      const before = await t.count("view"), empty = await t.look("section");
      await driver.show("plan"); await menu("armDrawSection");
      for (const [x, y] of [[-1, 3], [11, 3], [5, 5]]) { await driver.page.mouse.click(...driver.at(x, y)); await settle(800); }
      const after = await t.count("view"), drawn = await t.look("section");
      const changed = !(await driver.same(empty, drawn, 24));
      t.keep("section.png", drawn); await driver.show("plan");
      return [after === before + 1 && changed, `${before} → ${after}, section window changed ${changed} (section.png)`];
    });
  },

  async "section-updating"(t) {
    const { driver, page, step, settle, menu } = t;
    await t.small();
    await menu("armDrawSection");
    for (const [x, y] of [[-1, 3], [11, 3], [5, 5]]) { await page.mouse.click(...driver.at(x, y)); await settle(800); }
    await driver.idle(); await driver.arm("w"); await driver.enter("5, 1"); await driver.enter("4<90"); await driver.idle(); await settle(4000);
    await step("section-marked-then-current", "after undo the section is named updating, then the mark goes and the drawing differs", async () => {
      const before = await t.look("section");
      await page.evaluate((pattern) => {
        const mark = new RegExp(pattern, "u"); window.__marked = [];
        new MutationObserver((records) => { for (const record of records) for (const node of [record.target, ...record.addedNodes]) { const value = node.nodeType === 1 ? `${node.getAttribute("aria-label") ?? ""} ${node.childElementCount < 4 ? node.textContent : ""}` : node.textContent; if (mark.test(value)) window.__marked.push(performance.now()); } }).observe(document.body, { subtree: true, childList: true, attributes: true, characterData: true });
      }, t.say("Section · updating", "Schnitt · wird aktualisiert"));
      await driver.press("ControlOrMeta+z"); await settle(20000);
      const marked = await page.evaluate(() => window.__marked.length);
      const left = await page.locator(`[aria-label*="${t.say("Section · ", "Schnitt · ")}"]`).count();
      const changed = !(await driver.same(before, await t.look("section")));
      return [marked > 0 && left === 0 && changed, `marked ${marked} times, ${left} marks left, changed ${changed}`];
    });
  },

  async millimetres(t) {
    const { driver, step } = t;
    await t.house();
    const source = [resolve(process.cwd(), UNITS), join(homedir(), ".frz/ccx", UNITS)].find(existsSync);
    const wall = async () => { await t.openRow("Plot", "House", "Ground", t.say("Walls", "Wände"), ""); return t.ends(); };
    await step("ifc-millimetre-file", "the house stated in millimetres imports with its wall 0, 0 → 5, 0 (m)", async () => {
      if (!source) throw new Error("the unit fixture is not in the repository nor in ~/.frz/ccx");
      const file = JSON.parse(readFileSync(source, "utf8")).cases.find((row) => row.name.startsWith("millimetres")).file;
      await t.importFile(t.keep("house-mm.ifc", `${file.join("\n")}\n`));
      const found = await wall();
      return [Math.abs(found.b[0] - 5) < 1e-6 && Math.abs(found.b[1]) < 1e-6, `${found.from} → ${found.to}`];
    });
    await step("ifc-export-in-millimetre-project", "with the project in millimetres the exported IFC comes back with a 5 m wall", async () => {
      await driver.idle(); await t.choose("length_unit", t.say("Millimetres", "Millimeter"));
      const file = await t.download("house-again.ifc", () => t.menu("exportModel", { format: "ifc4" }));
      const unit = /IFCSIUNIT\(\*,\.LENGTHUNIT\.,([^,]*),\.METRE\.\)/u.exec(file.toString("utf8"))?.[1];
      await t.importFile(join(t.folder, "house-again.ifc"));
      const found = await wall(), x = found.b[0];
      return [Math.abs(x - 5) < 1e-6 || Math.abs(x - 5000) < 1e-6, `end x ${x}, file length prefix ${unit}`];
    });
  },

  async exports(t) {
    const { step, menu, download } = t;
    await t.house();
    await step("sheet-dxf-export", "a DXF with SECTION … EOF and line entities", async () => {
      const file = (await download("sheet.dxf", () => menu("exportSheets", { format: "dxf" }))).toString("utf8");
      return [file.includes("SECTION") && /\bEOF\s*$/u.test(file) && /LINE/u.test(file), `${file.length} characters`];
    });
    await step("ifc-colours-and-quantities", "the IFC4 export holds IFCSTYLEDITEM, IFCCOLOURRGB and IFCELEMENTQUANTITY", async () => {
      const file = (await download("styles.ifc", () => menu("exportModel", { format: "ifc4" }))).toString("utf8");
      const found = ["IFCSTYLEDITEM(", "IFCCOLOURRGB(", "IFCELEMENTQUANTITY("].map((name) => file.split(name).length - 1);
      return [found.every((count) => count > 0), found.join(", ")];
    });
  },

  async "title-block"(t) {
    const { driver, step, menu } = t, name = "Projekt Zeta 4711";
    await t.house();
    await step("title-block-follows-project", `the SVG of sheet A-101 with an empty project line prints "${name}"`, async () => {
      await t.openRow(t.say("Sheets", "Blätter"), "Floor plans");
      await t.setText("project", "");
      await driver.idle(); await t.setText("name", name);
      const file = (await t.download("sheet.svg", () => menu("exportSheets", { format: "svg" }))).toString("utf8");
      await t.openRow(t.say("Sheets", "Blätter"), "Floor plans"); await driver.properties();
      const hint = await t.input("project").getAttribute("placeholder");
      return [file.includes(name) && hint === `${t.say("From the project", "Aus dem Projekt")}: ${name}`, `in SVG ${file.includes(name)}, placeholder "${hint}"`];
    });
  },

  async mullions(t) {
    const { driver, step } = t;
    await t.house();
    const measure = async () => { await t.openRow(...storeyPath(t.say("Curtain walls", "Vorhangfassaden"), "Accept curtain")); await driver.properties(); return [await driver.inferred("area"), await driver.inferred("volume")]; };
    let inline = null;
    await step("mullion-section-quantities", "a curtain wall with I-section mullions has area > 0 and volume > 0", async () => {
      await t.variant("inline.json", (model) => curtain(model, { IShape: { width: 0.3, depth: 0.29, web: 0.0085, flange: 0.014 } }));
      inline = await measure();
      return [inline[0] > 0 && inline[1] > 0, `area ${inline[0]}, volume ${inline[1]}`];
    });
    await step("mullion-family-quantities", "the same section as a Profile family gives the same area and volume, also after a reload", async () => {
      if (!inline) throw new Error("there is no reference measure");
      await t.house();
      await t.variant("family.json", (model) => { heaFamily(model); curtain(model, { Family: { family: "fam-accept" } }); });
      const family = await measure(); await t.reload(); const cold = await measure();
      const near = (values) => values.every((value, index) => Math.abs(value - inline[index]) <= 0.01);
      return [near(family) && near(cold), `section ${inline}, family ${family}, after reload ${cold}`];
    });
  },

  async "stale-s1"(t) {
    const { driver, step, settle, menu } = t;
    for (const [id, edit] of [
      ["stale-s1-spot", async () => { await menu("armSpotElevation"); for (const at of [[0.5, 0.5], [0.55, 0.45]]) { await driver.page.mouse.click(...(await driver.within("plan", ...at))); await settle(900); } }],
      ["stale-s1-revision-cloud", () => t.create("Revision cloud", "Revisionswolke")],
    ]) await step(id, "the plan changes with the edit alone and shows the same after a reload", async () => {
      await t.small(); await t.reload();
      const before = await t.look(); await edit(); await settle(6000);
      const after = await t.look(); await t.reload(); const cold = await t.look();
      t.keep(`${id}-after.png`, after); t.keep(`${id}-reloaded.png`, cold);
      const changed = !(await driver.same(before, after, 24)), same = await driver.same(after, cold);
      return [changed && same, `changed ${changed}, same after reload ${same}`];
    });
  },

  async "stale-s2"(t) {
    const { driver, step, settle } = t;
    await t.small(); await t.create("Sheet", "Blatt"); await t.reload();
    await step("stale-s2-sheet-revision-cloud", "a revision cloud created on the sheet shows at once and after a reload", async () => {
      const before = await t.look("sheet");
      await t.openRow(t.say("Sheets", "Blätter"), ""); await t.create("Revision cloud", "Revisionswolke"); await settle(6000);
      const after = await t.look("sheet"); await t.reload(); const cold = await t.look("sheet");
      t.keep("s2-after.png", after); t.keep("s2-reloaded.png", cold);
      const changed = !(await driver.same(before, after)), same = await driver.same(after, cold);
      return [changed && same, `changed ${changed}, same after reload ${same}`];
    });
  },

  async "stale-s3"(t) {
    const { driver, step, settle } = t;
    await t.house();
    await step("stale-s3-glass-density", "the glass railing's mass rises with the glass density 2500 → 5000 and is the same after a reload", async () => {
      await t.variant("glass-railing.json", (model) => { model.railings["rl-cellar"].infill = { Glass: { thickness: 0.02 } }; });
      const mass = async () => { await t.openRow(...storeyPath(t.say("Railings", "Geländer"), "Cellar Stair Railing")); await driver.properties(); return driver.inferred("mass"); };
      const before = await mass();
      await t.libraryRow("m-glass", "Materials", "Materialien"); await t.setText("density", "5000"); await settle(5000);
      const after = await mass(); await t.reload(); const cold = await mass();
      return [after > before && after === cold, `before ${before}, after ${after}, after reload ${cold}`];
    });
  },

  async "stale-s4"(t) {
    const { driver, step, settle } = t, renamed = "WWWWWWWW MMMMMMMM WWWWWWWW";
    await t.house();
    await step("stale-s4-type-tag", "renaming the curtain wall type changes its Type tag in the plan at once and after a reload", async () => {
      await t.variant("type-tag.json", (model) => { curtain(model, rectangle(0.05, 0.15)); model.tags["tag-accept"] = { on: { Storey: { storey: "st-ground" } }, element: "cu-accept", category: "Type", offset: { x: 0, y: -1 }, style: "as-plan" }; });
      const plan = async () => { await t.planView("Plan Ground Floor"); return t.look(); };
      const before = await plan();
      await t.libraryRow("cwt-accept", "Curtain wall types", "Fassadentypen"); await t.setText("name", renamed); await settle(6000);
      const after = await plan(); await t.reload(); const cold = await plan();
      t.keep("s4-after.png", after); t.keep("s4-reloaded.png", cold);
      const changed = !(await driver.same(before, after)), same = await driver.same(after, cold);
      return [changed && same, `changed ${changed}, same after reload ${same}`];
    });
  },

  async "stale-s5"(t) {
    const { driver, page, step, settle } = t;
    await t.house();
    await step("stale-s5-finding-storey", "the unknown-code finding of the moved wall stands under Upper Floor, at once and after a reload", async () => {
      await t.variant("unknown-code.json", (model) => { model.classifications["w-g-spine"] = { "cs-din-276": "ZZ_99" }; });
      const under = async () => {
        await driver.panel(t.say("Diagnostics", "Diagnose"), t.say("Inspection", "Inspektion")); await settle(8000);
        for (let round = 0; round < 3; round += 1) for (const row of await page.locator('[role=treeitem][aria-expanded="false"][id*="bim-diagnostics"], [data-ui-node-key*="bim-diagnostics"][aria-expanded="false"]').all()) { await row.focus(); await page.keyboard.press("ArrowRight"); await settle(500); }
        return page.evaluate(() => {
          const path = [];
          for (const row of document.querySelectorAll("[role=treeitem]")) {
            const level = Number(row.getAttribute("aria-level")), name = row.innerText.trim().split("\n")[0];
            path.length = Math.max(0, level - 1); if (row.innerText.includes("ZZ_99") && !row.querySelector("[role=treeitem]")) return path.join(" > "); path[level - 1] = name;
          }
          return "no finding names ZZ_99";
        });
      };
      const before = await under();
      await t.openRow(...storeyPath(t.say("Walls", "Wände"), "Ground Spine")); await t.choose("storey", "Upper Floor"); await settle(5000);
      const after = await under(); await t.reload(); const cold = await under();
      return [before.includes("Ground Floor") && after.includes("Upper Floor") && cold.includes("Upper Floor"), `before "${before}", after "${after}", after reload "${cold}"`];
    });
  },

  async "stale-s6"(t) {
    const { driver, step, settle } = t;
    await t.house();
    await step("stale-s6-hidden-sweep", "Hide in view on a wall sweep changes the plan at once and it stays so after a reload", async () => {
      await t.variant("sweep.json", (model) => { model.wall_sweeps["ws-living-south"].profile = rectangle(0.5, 0.6); });
      const plan = async () => { await t.planView("Plan Ground Floor"); return t.look(); };
      const before = await plan();
      await t.openRow(...storeyPath(t.say("Walls", "Wände"), "Ground South"));
      await t.openRow(...storeyPath(t.say("Walls", "Wände"), "Ground South"), "Baseboard Living Room South");
      await t.menu("hideInView"); await settle(6000);
      const after = await plan(); await t.reload(); const cold = await plan();
      t.keep("s6-after.png", after); t.keep("s6-reloaded.png", cold);
      const changed = !(await driver.same(before, after)), same = await driver.same(after, cold);
      return [changed && same, `changed ${changed}, same after reload ${same}`];
    });
  },
};
//#endregion 🔖️Scenarios

/** 🗂️ The groups and, per scenario, the languages each runs: German only where words or number formats are what is checked. */
const GROUPS = {
  gate: { placement: "en", keyboard: "en" },
  features: { keyboard: "de", selection: "en", site: "en", annotations: "en", millimetres: "en,de", exports: "en", "title-block": "en,de", mullions: "en,de" },
  values: { "section-updating": "en,de", "stale-s1": "en", "stale-s2": "en", "stale-s3": "en", "stale-s4": "en", "stale-s5": "en", "stale-s6": "en" },
};
/** 🏷️ The component judged: `ccx` owes every check, the hotfix `1223f` (1223e with the building placement of the 3D window) only the checks of what it holds. */
const JUDGED = { ccx: () => true, "1223f": (name) => name === "placement" };
const only = process.env.ONLY?.split(","), group = process.env.GROUP, component = process.env.COMPONENT ?? "ccx";
if (!JUDGED[component]) { console.error(`COMPONENT is one of ${Object.keys(JUDGED)}`); process.exit(2); }
if (group && !GROUPS[group]) { console.error(`GROUP is one of ${Object.keys(GROUPS)}`); process.exit(2); }
for (const language of languages.split(",")) {
  for (const [name, run] of Object.entries(SCENARIOS)) {
    const wanted = group ? GROUPS[group][name]?.split(",").includes(language) : true;
    if (!wanted || (only && !only.includes(name))) continue;
    if (JUDGED[component](name)) await session(language, name, run);
    else console.log(`${language} NOT JUDGED ${name}: component ${component} does not hold it`);
  }
  if (!group || group === "values") console.log(`${language} NOT RUN stale-s7-dangling-material: the audit's edit creates a material under a chosen id, which no control of the editor allows`);
}
await browser.close();
console.log(failed.length ? `[accept-ccx] ${failed.length} failed: ${failed.join(", ")}` : "[accept-ccx] all checks passed");
process.exit(failed.length ? 1 : 0);
