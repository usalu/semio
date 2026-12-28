/** 🚶️ Walks a served glTF editor as visitors do, by roles and accessible names. Red for a step that fails, a failed request, another host or a console error.
 * usage: visit.mjs <origin> <out-folder> <journey…|all> — journeys: first de notfound narrow second example edit files animation picture offline */
import { execFileSync } from "node:child_process";
import { createRequire } from "node:module";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import sites from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🪪️site/🔣️.json" with { type: "json" };

const [origin, out, ...wanted] = process.argv.slice(2);
if (!origin || !out || !wanted.length) throw Error("usage: visit.mjs <origin> <out-folder> <journey…|all>");
const here = fileURLToPath(new URL(".", import.meta.url)), ticket = resolve(here, ".."), repository = resolve(here, "../../../../../../../..");
const { chromium } = createRequire(resolve(repository, "package.json"))("playwright");
const plan = JSON.parse(readFileSync(resolve(here, "fixtures/journey.json"), "utf8"));
const specimen = resolve(here, "fixtures/two-nodes.gltf");
const acceptance = resolve(ticket, "🗑️generated/acceptance");
const site = sites["stdio-gltf"];
mkdirSync(out, { recursive: true });

const expect = (truth, sentence) => { if (!truth) throw Error(sentence); console.log(`[visit] ok: ${sentence}`); };
const until = async (probe, sentence, timeout = 30000) => {
  for (const end = Date.now() + timeout; ; ) {
    if (await probe().catch(() => false)) return expect(true, sentence);
    if (Date.now() > end) throw Error(`never: ${sentence}`);
    await new Promise(done => setTimeout(done, 250));
  }
};
const canvas = page => page.locator('[data-surface-role] canvas').first();
const row = (page, name) => page.getByRole("treeitem", { name }).first();
const control = (page, caption) => page.getByRole("treeitem", { name: caption }).locator('input, [role="slider"]').or(page.getByLabel(caption, { exact: true })).first();
const button = (page, caption) => page.getByRole("button", { name: caption }).or(page.getByRole("treeitem", { name: caption })).first();
const picture = page => canvas(page).screenshot();
/** 🎨️ How many clearly different colours the viewport shows. */
const colours = async page => page.evaluate(async data => {
  const image = await createImageBitmap(await (await fetch(data)).blob()), surface = new OffscreenCanvas(image.width, image.height).getContext("2d");
  surface.drawImage(image, 0, 0);
  const pixels = surface.getImageData(0, 0, image.width, image.height).data, seen = new Set();
  for (let at = 0; at < pixels.length; at += 4) seen.add((pixels[at] >> 4) << 8 | (pixels[at + 1] >> 4) << 4 | pixels[at + 2] >> 4);
  return seen.size;
}, `data:image/png;base64,${(await picture(page)).toString("base64")}`);
const started = async page => {
  await canvas(page).waitFor({ state: "visible", timeout: 120000 });
  await page.waitForTimeout(3000);
};
const example = async (page, label) => {
  await page.locator('[id="playground.navbar.fixture"]').click();
  await page.getByRole("option", { name: label }).click();
  await page.waitForTimeout(4000);
};
/** 🛬️ Drops a file from outside onto the viewport. */
const drop = async (page, path) => page.evaluate(([name, data]) => {
  const transfer = new DataTransfer();
  transfer.items.add(new File([Uint8Array.from(atob(data), one => one.charCodeAt(0))], name));
  const target = document.querySelector("[data-surface-role] canvas") ?? document.body;
  for (const type of ["dragenter", "dragover", "drop"]) target.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: transfer }));
}, [basename(path), readFileSync(path).toString("base64")]);
/** 📂️ Picks a file through the editor's own shortcut and the browser's file chooser. */
const pick = async (page, path) => {
  await canvas(page).click({ position: { x: 5, y: 5 } });
  const chooser = page.waitForEvent("filechooser", { timeout: 30000 });
  await page.keyboard.press("ControlOrMeta+o");
  await (await chooser).setFiles(path);
  await page.waitForTimeout(4000);
};
/** 💾️ Presses a button that saves and returns the saved bytes, whether the page used a download or the save dialog. */
const saved = async (page, caption, name) => {
  await page.evaluate(() => { window.__saved = undefined; });
  const download = page.waitForEvent("download", { timeout: 60000 }).then(async one => readFileSync(await one.path()), () => undefined);
  await button(page, caption).click();
  const dialog = page.waitForFunction(() => window.__saved, undefined, { timeout: 60000 }).then(async handle => Buffer.from(await handle.jsonValue(), "base64"), () => undefined);
  const bytes = await Promise.race([download, dialog]) ?? await download ?? await dialog;
  expect(bytes?.length > 0, `"${caption}" saves a file`);
  writeFileSync(resolve(out, name), bytes);
  return bytes;
};
const saveDialog = () => {
  window.showSaveFilePicker = async () => {
    const parts = [];
    return { createWritable: async () => ({ write: async chunk => void parts.push(chunk.slice()), abort: async () => {}, close: async () => {
      const reader = new FileReader();
      reader.onload = () => { window.__saved = reader.result.split(",")[1]; };
      reader.readAsDataURL(new Blob(parts));
    } }) };
  };
};
const deselect = async page => {
  await canvas(page).click({ position: { x: 5, y: 5 } });
  await page.keyboard.press("Escape");
};
const firstMaterial = async (page, words) => {
  await row(page, words.resources).click().catch(() => undefined);
  await page.getByRole("treeitem").filter({ hasText: words.material }).first().click();
  await control(page, words.baseColor).waitFor({ timeout: 30000 });
};
const recolour = async (page, words) => {
  const colour = control(page, words.baseColor), before = await colour.inputValue(), next = before === "#ff0000" ? "#00ff00" : "#ff0000", shown = await picture(page);
  await colour.fill(next);
  await until(async () => await colour.inputValue() === next && !shown.equals(await picture(page)), "a new base colour shows in the inspector and the viewport", 10000);
  await canvas(page).click({ position: { x: 5, y: 5 } });
  await page.keyboard.press("ControlOrMeta+z");
  await until(async () => await control(page, words.baseColor).inputValue() === before, "undo brings the colour back", 10000);
};

const journeys = {
  first: async ({ page, words, language }) => {
    expect(await page.locator("html").getAttribute("lang") === language, `the page language is ${language}`);
    expect((await page.title()).includes("glTF"), "the title names the glTF editor");
    expect((await page.locator('meta[name="description"]').getAttribute("content")).includes("glTF"), "the description names glTF");
    expect((await page.locator('link[rel="icon"]').count()) > 0 && (await page.locator('meta[property="og:image"]').count()) === 1, "favicon and social picture are declared");
    for (const one of [words.outliner, words.inspector]) await until(async () => await page.getByText(one, { exact: true }).count() > 0, `the window "${one}" is there`);
    expect(await page.getByRole("button", { name: language === "de" ? "Deutsch" : "English" }).getAttribute("aria-pressed") === "true", "the language switch shows the current language");
  },
  de: async context => {
    await journeys.first(context);
    await example(context.page, context.words.materials);
    expect(await colours(context.page) > 16, "a German visitor sees the example");
  },
  example: async ({ page, words }) => {
    await example(page, words.materials);
    expect(await colours(page) > 16, "the viewport is not blank");
    await page.screenshot({ path: resolve(out, "example.png") });
  },
  edit: async ({ page, words }) => {
    await drop(page, specimen);
    for (const name of plan.nodes) await row(page, name).waitFor({ timeout: 60000 });
    await row(page, plan.nodes[1]).click();
    await until(async () => await control(page, words.name).inputValue() === plan.nodes[1], "selecting in the outliner shows the node in the inspector", 10000);
    await firstMaterial(page, words);
    await recolour(page, words);
  },
  files: async ({ page, words }) => {
    const large = resolve(acceptance, plan.picked), facts = large.replace(/\.glb$/, ".expected.json");
    expect(existsSync(large) && existsSync(facts), `the acceptance file ${plan.picked} is generated (acceptance/README.md step 1)`);
    const dropped = resolve(repository, plan.drop);
    expect(readFileSync(dropped).length > 49152, "the dropped file is above 48 KB");
    await drop(page, dropped);
    await until(async () => await page.getByRole("treeitem").count() > 3 && await colours(page) > 16, "a dropped file above 48 KB opens", 60000);
    await pick(page, large);
    await firstMaterial(page, words);
    expect(await colours(page) > 16, "a picked file above 48 KB opens");
    await recolour(page, words);
    await deselect(page);
    await saved(page, words.save, "saved.glb");
    const bun = execFileSync("sh", ["-c", "ls $HOME/Library/Caches/semio/runtimes/bun/*/bun 2>/dev/null | head -1 || command -v bun"]).toString().trim() || "bun";
    execFileSync(bun, [resolve(ticket, "acceptance/check-saved.ts"), resolve(out, "saved.glb"), facts], { cwd: repository, stdio: "inherit" });
    expect(true, "the saved .glb passes check-saved.ts");
    const rows = await page.getByRole("treeitem").allInnerTexts();
    for (const name of plan.malformed) {
      await drop(page, resolve(ticket, "fixtures/malformed", name));
      await page.waitForTimeout(3000);
      expect(JSON.stringify(await page.getByRole("treeitem").allInnerTexts()) === JSON.stringify(rows) && await colours(page) > 16, `${name} is refused and the document stays`);
    }
    await page.reload();
    await started(page);
    await until(async () => await page.getByRole("treeitem").count() > 3 && await colours(page) > 16, "a reload keeps the document", 60000);
  },
  animation: async ({ page, words }) => {
    await example(page, words.figure);
    const time = page.locator('[data-slot="rig-time"]');
    await time.waitFor({ timeout: 30000 });
    const rest = await time.innerText(), still = await picture(page);
    await page.getByRole("button", { name: words.play }).click();
    await until(async () => await time.innerText() !== rest && !still.equals(await picture(page)), "the animation plays", 15000);
    await page.getByRole("button", { name: words.pause }).click();
    const paused = await time.innerText();
    await page.waitForTimeout(1500);
    expect(await time.innerText() === paused, "pause holds the clip");
  },
  picture: async ({ page, words }) => {
    await example(page, words.materials);
    await deselect(page);
    const bytes = await saved(page, words.picture, "picture.png");
    expect(bytes.subarray(1, 4).toString() === "PNG", "the exported picture is a PNG");
  },
  narrow: async ({ page }) => {
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), "nothing scrolls sideways at 375 px");
    expect((await canvas(page).boundingBox()).width > 300, "the viewport uses the narrow screen");
    await page.screenshot({ path: resolve(out, "narrow.png") });
  },
  second: async ({ page, context, watch, words }) => {
    await drop(page, specimen);
    await row(page, plan.nodes[0]).waitFor({ timeout: 60000 });
    const other = watch(await context.newPage());
    await other.goto(origin);
    await other.locator("[data-surface-role] canvas, [role='alert'], [role='alertdialog']").first().waitFor({ timeout: 120000 });
    await other.screenshot({ path: resolve(out, "second-tab.png") });
    await other.close();
    await page.reload();
    await started(page);
    await row(page, plan.nodes[0]).waitFor({ timeout: 60000 });
    expect(true, "a second tab does not destroy the first tab's document");
  },
  offline: async ({ page, context, failed }) => {
    await drop(page, specimen);
    await row(page, plan.nodes[0]).waitFor({ timeout: 60000 });
    await page.locator('html[data-semio-offline="ready"]').waitFor({ timeout: 180000 });
    await context.setOffline(true);
    failed.length = 0;
    await page.reload();
    await started(page);
    await row(page, plan.nodes[0]).waitFor({ timeout: 60000 });
    expect(true, "without a network the editor starts and keeps the document");
  },
  notfound: async ({ page }) => {
    const response = await page.goto(new URL("missing/page", origin).href);
    expect(response.status() === 404, "a missing address answers 404");
    for (const one of ["en", "de"]) expect(await page.locator(`section[lang="${one}"] h1`).innerText() === site.notFound[one].title, `the missing page speaks ${one}`);
    await page.locator('a[href="/"]').first().click();
    await started(page);
    expect(true, "the missing page leads to the editor");
  },
};

const results = [];
for (const name of wanted.includes("all") ? Object.keys(journeys) : wanted) {
  const language = name === "de" ? "de" : "en";
  const browser = await chromium.launch({ args: ["--enable-unsafe-swiftshader"] });
  const context = await browser.newContext({ locale: language === "de" ? "de-DE" : "en-GB", viewport: name === "narrow" ? { width: 375, height: 740 } : { width: 1440, height: 900 }, hasTouch: name === "narrow", acceptDownloads: true });
  await context.addInitScript(saveDialog);
  const failed = [], outside = [], errors = [], began = Date.now();
  context.on("request", request => { const url = new URL(request.url()); if (!["data:", "blob:"].includes(url.protocol) && url.origin !== new URL(origin).origin) outside.push(request.url().slice(0, 120)); });
  context.on("requestfailed", request => failed.push(`${request.failure()?.errorText} ${decodeURIComponent(request.url())}`.slice(0, 200)));
  context.on("response", response => { if (response.status() >= 400 && !(name === "notfound" && response.status() === 404)) failed.push(`${response.status()} ${decodeURIComponent(response.url())}`.slice(0, 200)); });
  const watch = page => {
    page.on("pageerror", error => errors.push(String(error).slice(0, 300)));
    page.on("console", message => { if (message.type() === "error" && !(name === "notfound" && message.text().includes("404"))) errors.push(message.text().slice(0, 300)); });
    return page;
  };
  const page = watch(await context.newPage());
  let verdict = "pass";
  try {
    if (name !== "notfound") { await page.goto(origin); await started(page); }
    await journeys[name]({ page, context, watch, failed, language, words: plan.text[language] });
  } catch (error) {
    verdict = String(error).split("\n")[0].slice(0, 200);
    await page.screenshot({ path: resolve(out, `${name}-failed.png`) }).catch(() => undefined);
  } finally {
    if (verdict === "pass" && (failed.length || outside.length || errors.length)) verdict = `failed ${failed.length}, other hosts ${outside.length}, errors ${errors.length}`;
    for (const [label, lines] of [["failed", failed], ["outside", outside], ["error", errors]]) for (const line of [...new Set(lines)].slice(0, 6)) console.log(`[visit] ${label} ${line}`);
    results.push(`${verdict === "pass" ? "PASS" : "FAIL"} ${name} (${Math.round((Date.now() - began) / 1000)} s)${verdict === "pass" ? "" : ` — ${verdict}`}`);
    console.log(`[visit] ${results.at(-1)}`);
    await browser.close();
  }
}
writeFileSync(resolve(out, "journeys.txt"), `${results.join("\n")}\n`);
process.exitCode = results.every(line => line.startsWith("PASS")) ? 0 : 1;
