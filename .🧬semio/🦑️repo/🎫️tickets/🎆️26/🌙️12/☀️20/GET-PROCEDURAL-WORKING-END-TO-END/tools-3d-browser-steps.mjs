/** 🔭️ Browser checks of the section and measuring tools of the 3D viewport (release patches 45 and 46), real pointer and keys, in one headless Chromium:
 * `node tools-3d-browser-steps.mjs [base url]` (default http://127.0.0.1:6199/, the trial `site-browser.mjs` uses). Runs `tools-3d-browser-steps.json`,
 * prints one PASS/FAIL line per check and locale, writes screenshots to `🗑️generated/tools-3d/`, exits 1 on a failure. */
import { createRequire } from "node:module";
import { mkdirSync, readFileSync } from "node:fs";

const require = createRequire(new URL("../../../../../../../package.json", import.meta.url));
const { chromium } = require("playwright-core");
const THREE = require("three");
const plan = JSON.parse(readFileSync(new URL("./tools-3d-browser-steps.json", import.meta.url), "utf8"));
const BASE = process.argv[2] ?? plan.base;
const OUT = new URL("./🗑️generated/tools-3d/", import.meta.url).pathname;
mkdirSync(decodeURIComponent(OUT), { recursive: true });
const deadline = setTimeout(() => (console.log("TIMEOUT"), process.exit(2)), 600000);
const pause = (ms) => new Promise((done) => setTimeout(done, ms));
let failed = 0;

for (const profile of plan.profiles) {
  const context = await chromium.launchPersistentContext("", { headless: true, channel: "chromium", args: ["--js-flags=--max-old-space-size=1024", "--enable-unsafe-webgpu", "--use-angle=metal"], viewport: plan.viewport, locale: profile.locale });
  const page = context.pages()[0] ?? (await context.newPage());
  page.setDefaultTimeout(15000);
  const errors = [];
  page.on("pageerror", (error) => errors.push(String(error).slice(0, 200)));
  const words = plan.words[profile.language];
  const check = async (name, body) => {
    try {
      console.log(`PASS ${profile.locale} ${name}: ${(await body()) ?? ""}`);
    } catch (error) {
      failed += 1;
      console.log(`FAIL ${profile.locale} ${name}: ${String(error.message).split("\n")[0]}`);
      await page.screenshot({ path: decodeURIComponent(`${OUT}${profile.language}-${name.replaceAll(" ", "-")}.png`) }).catch(() => {});
    }
  };
  const need = (condition, message) => {
    if (!condition) throw new Error(message);
  };
  const host = page.locator(".semio-world-3d-host").locator("visible=true").first();
  const attribute = (name) => host.getAttribute(name);
  const sectionTool = host.locator("[data-slot=world-section-tool]");
  const measureTool = host.locator("[data-slot=world-measure-tool]");
  const button = (tool, name) => tool.getByRole("button", { name, exact: true });
  const said = async (tool) => (await tool.getByRole("status").innerText().catch(() => "")) || (await tool.getByRole("status").textContent());
  const rows = () => measureTool.getByRole("listitem").allTextContents();
  const selected = async () => JSON.parse((await attribute("data-selection-json")) ?? "{}").selectedIds ?? [];
  const section = async () => (await attribute("data-world-section")) ?? "none";

  /** 📐️ The camera the viewport reports, as a projection into page pixels and back to a ray. */
  const view = async () => {
    const pose = JSON.parse(await attribute("data-viewport-camera-json"));
    const box = await host.boundingBox();
    const orthographic = String(pose.projection ?? "").toLowerCase().includes("ortho");
    const camera = orthographic ? new THREE.OrthographicCamera(-box.width / 2, box.width / 2, box.height / 2, -box.height / 2, -100000, 100000) : new THREE.PerspectiveCamera(pose.fov ?? 45, box.width / box.height, 0.01, 100000);
    camera.zoom = orthographic ? (pose.zoom ?? 1) : 1;
    camera.up.set(...(pose.up ?? [0, 0, 1]));
    camera.position.set(...pose.position);
    camera.lookAt(new THREE.Vector3(...pose.target));
    camera.updateMatrixWorld(true);
    camera.updateProjectionMatrix();
    return {
      screen: (point) => {
        const p = new THREE.Vector3(...point).project(camera);
        return { x: box.x + ((p.x + 1) / 2) * box.width, y: box.y + ((1 - p.y) / 2) * box.height };
      },
      ray: ({ x, y }) => {
        const raycaster = new THREE.Raycaster();
        raycaster.setFromCamera(new THREE.Vector2(((x - box.x) / box.width) * 2 - 1, -(((y - box.y) / box.height) * 2 - 1)), camera);
        return raycaster.ray;
      },
    };
  };
  const corners = ([lx, ly, lz], [hx, hy, hz]) => [lx, hx].flatMap((x) => [ly, hy].flatMap((y) => [lz, hz].map((z) => [x, y, z])));
  const clickModel = async (point) => {
    const at = (await view()).screen(point);
    await page.mouse.move(at.x, at.y);
    await pause(150);
    await page.mouse.down();
    await page.mouse.up();
    await pause(300);
  };

  await check("open the box", async () => {
    await page.goto(`${BASE}${plan.route}`, { timeout: 60000 });
    await page.waitForSelector("[data-semio-os-ready]", { timeout: 180000, state: "attached" });
    await host.waitFor({ timeout: 60000 });
    const bar = page.locator('[id="ui.menuBar.actions"]');
    await bar.click();
    await page.locator('[role^="menuitem"][id$=".setActiveExample"]').last().click();
    await pause(800);
    const picker = page.getByRole("combobox").locator("visible=true").first();
    await picker.click();
    await page.getByRole("option", { name: new RegExp(words.example, "i") }).first().click();
    await page.getByRole("button", { name: /^(Execute|Ausführen)$/ }).locator("visible=true").first().click();
    await pause(plan.settleSeconds * 1000);
    need(((await attribute("data-meshes-json")) ?? "[]").length > 2, "the preview shows no mesh");
    return plan.box.example;
  });

  await page.evaluate(() => {
    window.__tools = { evaluations: 0 };
    new MutationObserver((list) => {
      for (const entry of list) if (/"(computing|queued)"/.test(entry.target.getAttribute("data-status-json") ?? "")) window.__tools.evaluations += 1;
    }).observe(document.body, { subtree: true, attributes: true, attributeFilter: ["data-status-json"] });
  });
  const geometry = () => Promise.all(["data-world-geometry-revision", "data-meshes-json", "data-instances-json"].map(attribute)).then(JSON.stringify);
  const before = await geometry().catch(() => "");

  await check("section by button", async () => {
    await button(sectionTool, words.section).click();
    need((await section()) === "capped", `section is ${await section()}`);
    need((await said(sectionTool)).includes(words.sectionOn), `announced: ${await said(sectionTool)}`);
    await button(sectionTool, words.section).click();
    need((await section()) === "none", "a second click leaves the cut");
    return "on, announced, off in one click";
  });

  await check("section by key and Escape", async () => {
    await host.focus();
    await page.keyboard.press("x");
    need((await section()) === "capped", "x does not turn it on");
    await page.keyboard.press("Escape");
    need((await section()) === "none", "Escape does not end it");
    return "x on, Escape off";
  });

  await check("section axis position flip", async () => {
    await button(sectionTool, words.section).click();
    await sectionTool.getByRole("radio", { name: "X" }).check();
    const slider = sectionTool.getByRole("slider");
    await slider.focus();
    await page.keyboard.press("Home");
    for (let i = 0; i < 25; i++) await page.keyboard.press("ArrowRight");
    need((await said(sectionTool)).includes(words.atHalf), `announced: ${await said(sectionTool)}`);
    await page.screenshot({ path: decodeURIComponent(`${OUT}${profile.language}-section-x.png`) });
    const lower = await said(sectionTool);
    await button(sectionTool, words.flip).click();
    need((await said(sectionTool)) !== lower, "flip changes nothing");
    await page.screenshot({ path: decodeURIComponent(`${OUT}${profile.language}-section-flipped.png`) });
    await button(sectionTool, words.flip).click();
    await button(sectionTool, words.section).click();
    return "X at 0.5, flipped and back";
  });

  await check("a click behind the cut selects nothing", async () => {
    const camera = await view();
    const whole = new THREE.Box3(new THREE.Vector3(...plan.box.min), new THREE.Vector3(...plan.box.max));
    const kept = new THREE.Box3(new THREE.Vector3(...plan.box.min), new THREE.Vector3(plan.box.min[0] + 0.25 * (plan.box.max[0] - plan.box.min[0]), plan.box.max[1], plan.box.max[2]));
    const screens = (box) => corners(box.min.toArray(), box.max.toArray()).map(camera.screen);
    const [all, left] = [screens(whole), screens(kept)];
    const span = (points, key) => [Math.min(...points.map((p) => p[key])), Math.max(...points.map((p) => p[key]))];
    const [lx, ly] = [span(left, "x"), span(left, "y")];
    let target;
    for (let i = 1; i < 40 && !target; i++)
      for (let j = 1; j < 40 && !target; j++) {
        const at = { x: span(all, "x")[0] + ((span(all, "x")[1] - span(all, "x")[0]) * i) / 40, y: span(all, "y")[0] + ((span(all, "y")[1] - span(all, "y")[0]) * j) / 40 };
        const outsideKept = at.x < lx[0] - 8 || at.x > lx[1] + 8 || at.y < ly[0] - 8 || at.y > ly[1] + 8;
        const ray = camera.ray(at);
        if (outsideKept && ray.intersectsBox(whole) && !ray.intersectsBox(kept)) target = at;
      }
    need(target, "no pixel of the model lies wholly behind the cut in this view");
    const click = async () => {
      await page.mouse.click(target.x, target.y);
      await pause(600);
    };
    await click();
    need((await selected()).length > 0, "control: without a section the pixel selects nothing either");
    await page.keyboard.press("Escape");
    await page.mouse.click((await host.boundingBox()).x + 8, (await host.boundingBox()).y + (await host.boundingBox()).height / 2);
    await pause(600);
    await button(sectionTool, words.section).click();
    await sectionTool.getByRole("radio", { name: "X" }).check();
    const slider = sectionTool.getByRole("slider");
    await slider.focus();
    await page.keyboard.press("Home");
    for (let i = 0; i < 25; i++) await page.keyboard.press("ArrowRight");
    await click();
    const hit = await selected();
    await button(sectionTool, words.section).click();
    need(hit.length === 0, `selected ${hit.join(", ")}`);
    return `pixel ${Math.round(target.x)},${Math.round(target.y)}`;
  });

  await check("two measurements with snapped corners", async () => {
    await button(measureTool, words.measure).click();
    need((await said(measureTool)).includes(words.first), `announced: ${await said(measureTool)}`);
    for (const [index, pair] of plan.box.pairs.entries()) {
      await clickModel(pair.from);
      need((await said(measureTool)).includes(words.second), "the first point was not taken");
      await clickModel(pair.to);
      const row = (await rows())[index];
      need(row === pair[profile.language], `row ${index + 1}: ${row ?? "missing"}`);
    }
    need((await rows()).length === 2, `${(await rows()).length} rows`);
    need((await selected()).length === 0, "measuring selected the model");
    await page.screenshot({ path: decodeURIComponent(`${OUT}${profile.language}-measured.png`) });
    return (await rows()).join(" | ");
  });

  await check("orbit while measuring keeps the measurements", async () => {
    const box = await host.boundingBox();
    const camera = await attribute("data-viewport-camera-json");
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await page.mouse.down();
    await page.mouse.move(box.x + box.width / 2 + 120, box.y + box.height / 2 + 30, { steps: 12 });
    await page.mouse.up();
    await pause(800);
    need((await attribute("data-viewport-camera-json")) !== camera, "a drag does not orbit");
    need((await rows()).length === 2 && (await said(measureTool)).length > 0, "the drag took a point");
    need(!(await said(measureTool)).includes(words.second), "the drag set a first point");
    return "camera moved, two rows";
  });

  await check("Escape ends measuring and one click clears", async () => {
    await host.focus();
    await page.keyboard.press("Escape");
    need((await button(measureTool, words.measure).getAttribute("aria-pressed")) === "false", "Escape does not end it");
    need((await rows()).length === 2, "Escape dropped the measurements");
    await button(measureTool, words.clear).click();
    need((await rows()).length === 0, "rows remain");
    await host.focus();
    await page.keyboard.press("m");
    need((await button(measureTool, words.measure).getAttribute("aria-pressed")) === "true", "m does not turn it on");
    await page.keyboard.press("m");
    return "kept after Escape, cleared, m toggles";
  });

  await check("tools are reachable by Tab", async () => {
    await host.focus();
    const seen = new Set();
    for (let i = 0; i < 60 && seen.size < 2; i++) {
      await page.keyboard.press("Tab");
      const name = await page.evaluate(() => document.activeElement?.closest("[data-slot=world-section-tool],[data-slot=world-measure-tool]")?.getAttribute("data-slot"));
      if (name) seen.add(name);
    }
    need(seen.size === 2, `reached ${[...seen].join(", ") || "neither"}`);
    return "both";
  });

  await check("no new evaluation and no page error", async () => {
    need((await page.evaluate(() => window.__tools.evaluations)) === 0, "a node went back to computing");
    need((await geometry()) === before, "the geometry was sent again");
    need(errors.length === 0, errors[0]);
    return "graph untouched";
  });
  await context.close();
}
clearTimeout(deadline);
process.exit(failed ? 1 : 0);
