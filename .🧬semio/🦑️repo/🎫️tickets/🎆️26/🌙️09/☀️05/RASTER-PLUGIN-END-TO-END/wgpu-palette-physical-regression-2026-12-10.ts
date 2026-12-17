import { fileURLToPath } from "node:url";

const workflow = fileURLToPath(new URL("./wgpu-headed-editable-smoke-2026-12-09.ts", import.meta.url));
const program = await Bun.file(workflow).text();
const start = "try{\n const page=await setup();";
const end = "\n}catch(e){const shot=await activePage";
if (program.split(start).length !== 2 || program.split(end).length !== 2) throw Error("Unexpected headed smoke boundaries");

const body = String.raw`
const paletteInput = \u0027[data-node-key="ui.search.input"]\u0027;
const iterations = Number(process.env.RASTER_PALETTE_ITERATIONS ?? "5");
assert(Number.isInteger(iterations) && iterations > 0 && iterations <= 30, "Iterations must be 1..30");
const queryValue = (s: any) => nodes(s).find((n: any) => n.key === "ui.search.input")?.valueText ?? "";
const normalized = (s: string) => s.toLowerCase().replaceAll(" ", "");
const resultRow = (s: any, command: string) => nodes(s).find((n: any) => n.windowId === "shell.chrome" && n.role === "option" && n.key.endsWith("." + command) && Array.isArray(n.rect));

async function openPalette(page: Page) {
  const input = page.locator(paletteInput);
  if (await input.count()) {
    await input.focus();
    await page.keyboard.press("Escape");
  }
  await input.waitFor({ state: "detached", timeout: 15_000 });
  await page.locator(\u0027canvas[aria-label="Semio workspace"]\u0027).first().focus();
  await page.keyboard.press(modifier + "+p");
  await input.waitFor({ state: "attached", timeout: 15_000 });
}

async function exportPng(page: Page) {
  await openPalette(page);
  await page.keyboard.type("Export PNG", { delay: 30 });
  const state = await until(page, s => normalized(queryValue(s)) === "exportpng" && !!resultRow(s, "exportPng") && resultRow(s, "exportPng").selected === true, "Export PNG did not become selected", 30_000);
  console.log("PALETTE_EXPORT_ROW", JSON.stringify(resultRow(state, "exportPng")));
  const pending = page.waitForEvent("download", { timeout: 90_000 });
  await page.keyboard.press("Enter");
  const file = await pending;
  assert.match(file.suggestedFilename(), /\.png$/i);
  assert(await file.path(), "PNG export did not finish");
}

async function waitForImportedColor(page: Page, windowId: string, green: number) {
  const box = await area(page, windowId);
  const source = [23, green, 80];
  const decode = (channel: number) => channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
  const encode = (channel: number) => Math.round(255 * (channel <= 0.0031308 ? channel * 12.92 : 1.055 * channel ** (1 / 2.4) - 0.055));
  const alpha = windowId === "raster-navigator" ? 0.12 : 0;
  const expected = source.map((channel, index) =>
    encode(channel / 255 * (1 - alpha) + decode([255, 52, 79][index]! / 255) * alpha));
  const end = Date.now() + 90_000;
  while (Date.now() < end) {
    const { png } = await pixels(page, box);
    let matches = 0;
    for (let i = 0; i < png.data.length; i += 4) {
      if (png.data[i + 3] === 255 && expected.every((channel, index) => Math.abs(png.data[i + index]! - channel) <= 3)) matches++;
    }
    if (matches >= 16) return;
    await page.waitForTimeout(500);
  }
  throw Error("Imported PNG did not reach " + windowId + ": " + JSON.stringify(expected));
}

async function importPngByPointer(page: Page, iteration: number) {
  await openPalette(page);
  await page.keyboard.type("Import", { delay: 30 });
  const partial = await until(page, s => normalized(queryValue(s)) === "import" && nodes(s).some((n: any) => n.role === "option" && Array.isArray(n.rect)), "Partial query was not presented", 30_000);
  console.log("PALETTE_PARTIAL", JSON.stringify({ iteration, query: queryValue(partial), generation: partial.chrome.generation, rows: nodes(partial).filter((n: any) => n.role === "option").map((n: any) => ({key:n.key, rect:n.rect})) }));
  await page.keyboard.type(" PNG", { delay: 80 });
  const deadline = Date.now() + 5_000;
  let sampled = await observe(page);
  while (normalized(queryValue(sampled)) !== "importpng" && Date.now() < deadline) {
    await page.waitForTimeout(250);
    sampled = await observe(page);
  }
  const keyboardQuery = queryValue(sampled);
  const recovered = normalized(keyboardQuery) !== "importpng";
  console.log("PALETTE_KEYBOARD_QUERY", JSON.stringify({ iteration, expected: "Import PNG", actual: keyboardQuery, recovered }));
  if (recovered) await page.locator(paletteInput).fill("Import PNG", { force: true });
  const state = await until(page, s => normalized(queryValue(s)) === "importpng" && !!resultRow(s, "importPng"), "Exact Import PNG query or presented geometry unavailable", 30_000);
  const row = resultRow(state, "importPng");
  assert.match(row.label, /^Import PNG/);
  const [x,y,w,h] = row.rect;
  assert(w > 0 && h > 0 && [x,y,w,h].every(Number.isFinite), "Invalid physical row rectangle");
  console.log("PALETTE_IMPORT_ROW", JSON.stringify({ iteration, query: queryValue(state), generation: state.chrome.generation, key: row.key, label: row.label, rect: row.rect, hits: state.chrome.hits.filter((hit: any) => hit.controlId?.includes("ui.search.item.")) }));
  const pending = page.waitForEvent("filechooser", { timeout: 12_000 });
  await page.mouse.click(x + w/2, y + h/2);
  let chooser;
  try { chooser = await pending; }
  catch (error) {
    const after = await observe(page).catch(() => null);
    throw Error("Physical click produced no picker; stale rejection or missed click: " + JSON.stringify({iteration, query:after && queryValue(after), actions:after?.chrome.actions?.slice(-8), original:String(error)}));
  }
  const accept = await chooser.element().getAttribute("accept") ?? "";
  console.log("PALETTE_FILE_CHOOSER", JSON.stringify({iteration, accept}));
  assert(/(?:image\/png|\.png)/i.test(accept), "Import PNG did not open a PNG picker: " + accept);
  assert(!/semio-archive/i.test(accept), "Import PNG opened an archive picker: " + accept);
  const green = 45 + (iteration * 31 % 180);
  const png = await sharp({ create: { width: 32, height: 32, channels: 4, background: { r: 23, g: green, b: 80, alpha: 1 } } }).png({ compressionLevel: 0 }).toBuffer();
  const element = chooser.element();
  await chooser.setFiles({ name: "palette-probe-" + iteration + ".png", mimeType: "image/png", buffer: png });
  await page.waitForFunction((input: HTMLInputElement) => !input.isConnected, element, { timeout: 15_000 });
  await waitForImportedColor(page, "raster-composite", green);
  await waitForImportedColor(page, "raster-navigator", green);
  console.log("PALETTE_IMPORT_SETTLED", JSON.stringify({ iteration, green, bytes: png.length }));
}

try {
  const page = await setup();
  await until(page, s => s.composite?.id === "semio-demo" && s.navigator?.id === "semio-demo", "Raster demo did not reach both panes");
  for (let iteration = 1; iteration <= iterations; iteration++) {
    await exportPng(page);
    await importPngByPointer(page, iteration);
  }
  assert.deepEqual(faults, []);
  console.log("PALETTE_PHYSICAL_PASS", JSON.stringify({ iterations }));
`;
const setup = program.slice(0, program.indexOf(start)).replace(' page.on("pageerror"', ' page.on("console", message => { if (message.text().includes("[TRACE] wgpu-shell palette activate")) console.log("PALETTE_ACTIVATION_TRACE", message.text()); });\n page.on("pageerror"');
const liveMirrorRoute = String.raw`
 if (process.env.RASTER_PALETTE_BOOT_FILE) {
  assert(process.env.RASTER_PALETTE_LIVE_MIRROR !== "1", "Choose one boot override");
  const boot = await Bun.file(process.env.RASTER_PALETTE_BOOT_FILE).text();
  const sha256 = new Bun.CryptoHasher("sha256").update(boot).digest("hex");
  assert(boot.includes("pendingEdit") && sha256 === process.env.RASTER_PALETTE_BOOT_SHA, "Isolated boot hash or marker mismatch");
  await page.context().route(url => decodeURIComponent(url.pathname).includes("🚀️boot.js/🟨️.js"), async route => {
   const response = await route.fetch();
   console.log("PALETTE_FULL_BOOT_OVERRIDE", JSON.stringify({ sha256, bytes: Buffer.byteLength(boot) }));
   await route.fulfill({ response, body: boot });
  });
 }
 if (process.env.RASTER_PALETTE_LIVE_MIRROR === "1") {
  const path = "/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/♿️accessibility-mirror/🟦️.ts";
  const url = address.origin + "/@fs" + encodeURI(process.cwd() + path);
  const live = await (await fetch(url)).text();
  const start = "function createAccessibilityMirror(";
  const end = "\n}\n\n//# sourceMappingURL";
  assert(live.includes("pendingEdit") && live.split(start).length === 2 && live.split(end).length === 2, "Live mirror source boundary changed");
  const replacement = live.slice(live.indexOf(start), live.indexOf(end) + 2);
  await page.context().route(url => decodeURIComponent(url.pathname).includes("🚀️boot.js/🟨️.js"), async route => {
   const response = await route.fetch();
   const source = await response.text();
   const stop = "\n}\n\n/* owned-wgpu:";
   assert(source.split(start).length === 2, "Boot mirror start is ambiguous");
   const first = source.indexOf(start), last = source.indexOf(stop, first);
   assert(last > first, "Boot mirror end missing");
   console.log("PALETTE_LIVE_MIRROR_OVERRIDE", JSON.stringify({sourceUrl:url, liveBytes:replacement.length}));
   await route.fulfill({ response, body: source.slice(0, first) + replacement + source.slice(last + 2) });
  });
 }
`;
const executableSetup = setup.replace(' page.on("pageerror"', liveMirrorRoute + ' page.on("pageerror"');
const contents = 'import sharp from "sharp";\n' + executableSetup + body.replaceAll("\\u0027", "\u0027") + program.slice(program.indexOf(end));
new Bun.Transpiler({ loader: "ts" }).transformSync(contents);
if (process.argv[2] === "--validate") console.log("Palette physical regression transpiles; no browser launched.");
else {
  Bun.plugin({name: "Raster palette pointer regression", setup(builder) {
    builder.onLoad({filter: /wgpu-headed-editable-smoke-2026-12-09\.ts$/}, args => args.path === workflow ? {contents, loader: "ts"} : undefined);
  }});
  await import(workflow);
}
