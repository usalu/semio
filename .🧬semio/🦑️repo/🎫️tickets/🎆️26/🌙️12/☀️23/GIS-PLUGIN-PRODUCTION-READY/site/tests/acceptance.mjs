/** ✅️ Drives the built site like a person: selection keys, geometry, colouring, exports, undo, reload and terrain brushes. Usage: node acceptance.mjs <origin> [screenshot folder] */
import { launchBrowser } from "./browser.mjs";
import { selectedCount } from "./buffer-artifact-observation.mjs";
import { floodIncreased, readFloodMetrics } from "./terrain-flood-readout.mjs";
const [origin, shots] = process.argv.slice(2);
const square = (x, y, size) => [[x, y], [x + size, y], [x + size, y + size], [x, y + size], [x, y]];
const feature = (properties, geometry) => ({ type: "Feature", properties, geometry });
const sample = { type: "FeatureCollection", features: [
  feature({ name: "Donut", kind: "park", size: 12 }, { type: "Polygon", coordinates: [square(8, 47, 0.4), square(8.1, 47.1, 0.15)] }),
  feature({ name: "Cutter", kind: "lake", size: 4 }, { type: "Polygon", coordinates: [square(8.3, 47.2, 0.3)] }),
  feature({ name: "Way", kind: "road", size: 2 }, { type: "LineString", coordinates: [[8, 46.9], [8.5, 46.95], [9, 46.9]] }),
  ...[1, 2, 3].map((index) => feature({ name: `P${index}`, kind: "stop", size: index * 7 }, { type: "Point", coordinates: [8.65 + index * 0.02, 47.1 + index * 0.05] })),
] };
const failures = [];
const check = (name, passed, seen) => { console.log(passed ? "ok  " : "FAIL", name, passed ? "" : JSON.stringify(seen)?.slice(0, 400)); if (!passed) failures.push(name); };
const { context, close } = await launchBrowser();
const page = await context.newPage(), problems = [];
page.on("pageerror", (error) => problems.push(error.message));
page.on("console", (message) => { if (message.type() === "error") problems.push(message.text().slice(0, 300)); });
const status = () => page.evaluate(() => [...document.querySelectorAll("[role=status],[role=alert]")].map((node) => node.textContent.trim()).filter(Boolean).join(" | "));
const until = async (test, limit = 8000) => { let seen; for (const start = Date.now(); Date.now() - start < limit; await page.waitForTimeout(100)) if (test(seen = await status())) return [true, seen]; return [false, seen]; };
const ready = () => page.waitForFunction(() => {
  const covers = [...document.querySelectorAll("[data-editor-cover]")];
  const canvas = [...document.querySelectorAll("canvas")].some((node) => node.clientWidth > 200 && node.clientHeight > 200);
  const notices = [...document.querySelectorAll("[role=status],[role=alert]")].map((node) => node.textContent).join(" ");
  return canvas && covers.every((node) => !node.getClientRects().length) && document.body.innerText.includes("Inspection")
    && !/Loading|Opening|Rebuilding|Drawing|Restoring/.test(notices);
}, undefined, { timeout: 60000 });
const openEditor = async (variant) => {
  const started = performance.now();
  await page.goto(`${origin}/${variant}/`);
  await ready();
  console.log(`${variant}: editor ready in ${Math.round(performance.now() - started)} ms`);
};
const drop = (name, text) => page.evaluate(([file, body]) => {
  const data = new DataTransfer(), canvas = [...document.querySelectorAll("canvas")].sort((a, b) => b.clientWidth - a.clientWidth)[0];
  data.items.add(new File([body], file));
  for (const type of ["dragenter", "dragover", "drop"]) canvas.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, composed: true, dataTransfer: data, clientX: 640, clientY: 400 }));
}, [name, text]);
const shot = async (name) => { if (shots) await page.screenshot({ path: `${shots}/${name}.jpg`, type: "jpeg", quality: 60 }); };
const menuAt = async ([x, y], ...names) => { await page.mouse.click(x, y, { button: "right" }); for (const name of names) await page.getByRole("menuitem", { name }).first().click({ timeout: 5000 }); };
const selected = (count) => until((text) => selectedCount(text, count));
const focusEvidence = (mode) => page.evaluate((mode) => {
  const describe = (node) => {
    if (!node) return null;
    const rect = node.getBoundingClientRect();
    const ancestors = [];
    for (let current = node; current; current = current.parentElement) if (current.hidden || current.inert || current.getAttribute("aria-hidden") === "true" || current.hasAttribute("data-window-focus-boundary") || current.hasAttribute("data-surface-id")) ancestors.push({ tag: current.tagName, id: current.id, hidden: current.hidden, inert: current.inert, ariaHidden: current.getAttribute("aria-hidden"), owner: current.getAttribute("data-window-focus-owner"), surface: current.getAttribute("data-surface-id"), controller: current.getAttribute("data-controller-id") });
    return { html: node.outerHTML.slice(0, 500), rect: { x: rect.x, y: rect.y, width: rect.width, height: rect.height }, display: getComputedStyle(node).display, visibility: getComputedStyle(node).visibility, ancestors };
  };
  return { mode, active: describe(document.activeElement), canvases: [...document.querySelectorAll("canvas")].map(describe), surfaces: [...document.querySelectorAll("[data-surface-id]")].map(describe), dialogs: [...document.querySelectorAll("[role=dialog]")].map(describe), controls: [...document.querySelectorAll("button,[role=menuitem]")].filter((node) => node.getClientRects().length).map((node) => ({ role: node.getAttribute("role"), label: node.getAttribute("aria-label"), text: node.textContent.trim(), disabled: node.disabled })), status: [...document.querySelectorAll("[role=status],[role=alert]")].map((node) => node.textContent.trim()).filter(Boolean) };
}, mode);
try {
  await openEditor("map");
  await page.waitForTimeout(1500);
  await page.keyboard.press("ControlOrMeta+a");
  check("select all by key", ...(await selected(305)));
  await page.keyboard.press("Delete");
  await page.waitForTimeout(1500);
  await drop("sample.geojson", JSON.stringify(sample));
  check("import is saved", ...(await until((text) => text.includes("Saved in this browser") && !/could not/.test(text), 15000)));
  await page.waitForTimeout(1500);
  await page.mouse.click(220, 500);
  await page.keyboard.press("ControlOrMeta+a");
  check("import holds six features", ...(await selected(6)));
  await page.keyboard.press("Escape");
  await page.waitForTimeout(500);
  await page.keyboard.press("Escape");
  check("escape clears the selection", ...(await until((text) => !text.includes("6 features selected"))));
  await menuAt([220, 500], /Colour by Attribute/, /kind/);
  const legend = await page.waitForFunction(() => /kind\s*\n?\s*lake/.test(document.body.innerText), undefined, { timeout: 6000 }).then(() => true, () => false);
  check("class legend", legend, await page.evaluate(() => document.body.innerText.slice(0, 600)));
  await shot("legend");
  await menuAt([220, 500], /Select by Attribute/, /^\d? ?kind/, /park/);
  check("select by attribute", ...(await until((text) => /Donut selected/.test(text))));
  await menuAt([350, 250], /Geometry/, /Buffer Selection/, /1 km/);
  await page.waitForTimeout(1500);
  await page.keyboard.press("ControlOrMeta+a");
  check("buffer adds a region", ...(await selected(7)));
  await page.keyboard.press("ControlOrMeta+z");
  await page.waitForTimeout(1500);
  await page.keyboard.press("ControlOrMeta+a");
  check("undo removes it", ...(await selected(6)));
  await page.keyboard.press("ControlOrMeta+Shift+z");
  await page.waitForTimeout(1500);
  await page.keyboard.press("ControlOrMeta+a");
  check("redo brings it back", ...(await selected(7)));
  await page.waitForTimeout(2500);
  await page.reload();
  await until((text) => text.includes("Saved in this browser"), 30000);
  await ready();
  await page.waitForTimeout(1500);
  await page.keyboard.press("ControlOrMeta+a");
  check("reload keeps the map", ...(await selected(7)));
  await page.getByRole("button", { name: "Command" }).first().click();
  await page.getByRole("tab", { name: "Document" }).click();
  await page.waitForTimeout(500);
  check("no technical commands on offer", (await page.getByText(/^Patch (Positions|Routes?)$/).count()) === 0);
  await page.getByRole("button", { name: /Buffer Selection/ }).first().click();
  const distance = page.locator("[id$='bufferSelection.arg.distance.input']");
  await distance.fill("750");
  await distance.press("Tab");
  await page.getByRole("button", { name: "Execute" }).last().click();
  await page.waitForTimeout(2500);
  await page.getByRole("button", { name: "Command" }).first().click();
  await page.waitForTimeout(500);
  await page.keyboard.press("ControlOrMeta+z");
  await page.waitForTimeout(1500);
  const editorCanvas = page.locator("[data-surface-id=\"window:gis2d-main\"] canvas[role=application]:visible");
  await editorCanvas.focus();
  const baselineFocused = await editorCanvas.evaluate((canvas) => document.activeElement === canvas);
  if (!baselineFocused) console.log("editor baseline focus evidence", JSON.stringify(await focusEvidence("editor-baseline")));
  check("editor baseline map receives focus", baselineFocused);
  await page.keyboard.press("ControlOrMeta+a");
  const [baselineReady, baselineStatus] = await until((text) => /(?:^|\D)([78]) features selected\b/.test(text));
  check("viewer baseline selected", baselineReady, baselineStatus);
  const baselineCount = baselineStatus?.match(/(?:^|\D)([78]) features selected\b/)?.[1];
  await page.getByRole("button", { name: /^Viewer/ }).click();
  await page.waitForTimeout(6000);
  const zoomed = await page.evaluate(() => [...document.querySelectorAll("*")].map((node) => node.childElementCount === 0 ? node.textContent.trim() : "").find((text) => /^[\d.,]+ k?m$/.test(text)) ?? "");
  check("the viewer opens where the features are", /^(?:[1-9]\d?|100) km$/.test(zoomed), zoomed);
  await shot("viewer");
  const mapCanvas = page.locator("[data-surface-id=\"window:gis2d-view-map\"] canvas[role=application]:visible");
  await mapCanvas.focus();
  const viewerFocused = await mapCanvas.evaluate((canvas) => document.activeElement === canvas);
  if (!viewerFocused) console.log("viewer focus evidence", JSON.stringify(await focusEvidence("viewer")));
  check("viewer map receives focus", viewerFocused);
  await page.keyboard.press("Delete");
  await page.waitForTimeout(1000);
  await page.getByRole("button", { name: /^Editor/ }).click();
  await page.waitForTimeout(6000);
  await editorCanvas.focus();
  const editorFocused = await editorCanvas.evaluate((canvas) => document.activeElement === canvas);
  await page.keyboard.press("ControlOrMeta+a");
  const viewerUnchanged = await until((text) => Boolean(baselineCount) && selectedCount(text, baselineCount));
  if (!editorFocused || !viewerUnchanged[0]) console.log("editor focus evidence", JSON.stringify({ baselineCount, ...(await focusEvidence("editor")) }));
  check("editor map receives focus", editorFocused);
  check("the viewer changes nothing", ...viewerUnchanged);
  const coordinates = page.getByRole("combobox", { name: "Search places" });
  await coordinates.fill("46.9480, 7.4474");
  await coordinates.press("Enter");
  check("typed coordinates", ...(await until((text) => /46\.948/.test(text))));
  await shot("map");

  const openLibrary = async () => {
    await page.getByRole("menubar", { name: "Menu bar" }).getByRole("menuitem", { name: "File", exact: true }).click();
    await page.getByRole("menuitem", { name: /^Documents in this browser/ }).click();
    await page.getByRole("heading", { name: "Documents in this browser" }).waitFor();
  };
  const library = page.locator("[data-semio-document-library]");
  const rows = library.locator("[data-semio-document-id]");
  const activeDocumentRow = () => rows.locator("button[aria-current=true]").locator("xpath=ancestor::li[1]");
  const waitForNewDocument = (previous) => page.waitForFunction((id) => {
    const row = document.querySelector("[data-semio-document-library] [data-semio-document-id] button[aria-current=true]")?.closest("[data-semio-document-id]");
    return Boolean(row && row.getAttribute("data-semio-document-id") !== id);
  }, previous);
  await openLibrary();
  await page.waitForFunction(() => document.querySelectorAll("[data-semio-document-library] [data-semio-document-id]").length === 1);
  const firstDocument = await rows.first().getAttribute("data-semio-document-id");
  check("initial document is listed", Boolean(firstDocument), firstDocument);
  await library.getByRole("button", { name: "New document", exact: true }).click();
  await library.waitFor({ state: "hidden" });
  await editorCanvas.waitFor({ state: "visible" });
  await ready();
  await drop("second.geojson", JSON.stringify({ type: "FeatureCollection", features: sample.features.slice(3, 5) }));
  check("second document is saved", ...(await until((text) => text.includes("Saved in this browser"), 30000)));
  await editorCanvas.focus();
  await page.keyboard.press("ControlOrMeta+a");
  check("a new document takes an import", ...(await selected(2)));
  await page.reload();
  await ready();
  await editorCanvas.focus();
  await page.keyboard.press("ControlOrMeta+a");
  check("reload opens the newest document", ...(await selected(2)));
  await openLibrary();
  await page.waitForFunction(() => document.querySelectorAll("[data-semio-document-library] [data-semio-document-id]").length >= 2);
  const ids = await rows.evaluateAll((items) => items.map((item) => item.getAttribute("data-semio-document-id")));
  const secondDocument = await rows.locator("button[aria-current=true]").locator("xpath=ancestor::li[1]").getAttribute("data-semio-document-id");
  check("reload leaves exactly two documents", ids.length === 2 && ids.includes(firstDocument) && Boolean(secondDocument) && secondDocument !== firstDocument, ids);
  const previous = library.locator(`[data-semio-document-id="${firstDocument}"]`);
  await previous.getByRole("button", { name: /^Open / }).click();
  await library.waitFor({ state: "hidden" });
  await editorCanvas.waitFor({ state: "visible" });
  await ready();
  await editorCanvas.focus();
  await page.keyboard.press("ControlOrMeta+a");
  check("the first document remains available", ...(await selected(7)));
  await openLibrary();
  const secondRow = library.locator(`[data-semio-document-id="${secondDocument}"]`);
  await secondRow.getByRole("button", { name: /^Delete / }).click();
  await secondRow.waitFor({ state: "detached" });
  check("the second document is removed from the list", await rows.count() === 1, await rows.count());
  await library.getByRole("button", { name: "Back to the document" }).click();
  await page.reload();
  await ready();
  await editorCanvas.focus();
  await page.keyboard.press("ControlOrMeta+a");
  check("a deleted document stays away", ...(await selected(7)));

  const newFromFile = async () => {
    await page.getByRole("menubar", { name: "Menu bar" }).getByRole("menuitem", { name: "File", exact: true }).click();
    await page.getByRole("menu", { name: "File", exact: true }).getByRole("menuitem", { name: "New", exact: true }).click();
  };
  await newFromFile();
  await ready();
  await openLibrary();
  await waitForNewDocument(firstDocument);
  const fileCreated = await activeDocumentRow().getAttribute("data-semio-document-id");
  check("Map File New opens a distinct document", Boolean(fileCreated) && fileCreated !== firstDocument && await rows.count() === 2, fileCreated);
  await library.getByRole("button", { name: "Back to the document" }).click();
  await ready();
  await drop("from-file-new.geojson", JSON.stringify({ type: "FeatureCollection", features: sample.features.slice(3, 5) }));
  await editorCanvas.focus();
  await page.keyboard.press("ControlOrMeta+a");
  check("Map File New starts without sample geometry", ...(await selected(2)));

  await openEditor("terrain");
  await page.waitForTimeout(2500);
  await page.keyboard.press("ControlOrMeta+a");
  check("terrain: select all by key", ...(await selected(4)));
  await page.waitForTimeout(6500);
  check("terrain: the selection stays", ...(await selected(4)));
  await page.mouse.move(300, 200); await page.mouse.down(); await page.mouse.move(610, 480, { steps: 12 }); await page.waitForTimeout(300); await shot("terrain-rectangle"); await page.mouse.up();
  check("terrain: a rectangle selects", ...(await until((text) => /(?:3|2) features selected/.test(text))));
  await shot("terrain-selected");
  let one = [false, ""];
  for (let y = 340; y < 410 && !one[0]; y += 6) { await page.mouse.click(669, y); one = await until((text) => /selected, \d of 4/.test(text), 500); }
  check("terrain: a click selects one", ...one);
  await page.mouse.click(300, 200);
  check("terrain: a click beside it clears", ...(await until((text) => /Selection cleared/i.test(text))));
  const water = page.getByRole("checkbox", { name: "Water level", exact: true });
  if (!(await water.isVisible())) {
    await page.locator("summary").filter({ hasText: "Elevation · Hypsometric" }).click();
  }
  await water.click();
  const waterLabel = { name: "Height of the water level in metres", exact: true };
  const waterSlider = page.getByRole("slider", waterLabel);
  const waterNumber = page.getByRole("spinbutton", waterLabel);
  const metric = (label) => page.locator("dt").filter({ hasText: label }).evaluate((term) => term.nextElementSibling?.textContent);
  const readFlood = async () => readFloodMetrics(await metric(/^Flooded area$/u), await metric(/^Water volume$/u));
  const observeFloodChange = async (before, label) => {
    const deadline = Date.now() + 5000;
    let after = await readFlood();
    while (!floodIncreased(before, after) && Date.now() < deadline) {
      await page.waitForTimeout(100);
      after = await readFlood();
    }
    check(label, floodIncreased(before, after), { before, after });
    return after;
  };
  const initialFlood = await readFlood();
  const previousSlider = Number(await waterSlider.inputValue());
  await waterSlider.press("ArrowRight");
  const nextSlider = Number(await waterSlider.inputValue());
  check("terrain: water slider increases with Right", nextSlider > previousSlider, [previousSlider, nextSlider]);
  const sliderFlood = await observeFloodChange(initialFlood, "terrain: slider arrow updates flooded area and water volume");
  const previousNumber = Number(await waterNumber.inputValue());
  await waterNumber.press("ArrowUp");
  const nextNumber = Number(await waterNumber.inputValue());
  check("terrain: water number increases by 0.1 m with Up", Math.abs(nextNumber - previousNumber - 0.1) < 1e-8, [previousNumber, nextNumber]);
  check("terrain: native water controls show the same height", Math.abs(Number(await waterSlider.inputValue()) - nextNumber) < 1e-8, nextNumber);
  await observeFloodChange(sliderFlood, "terrain: number arrow updates flooded area and water volume");
  await water.click();
  const terrainViewport = page.getByRole("group", { name: "Terrain view", exact: true });
  const readCamera = async () => JSON.parse(await terrainViewport.getAttribute("data-viewport-camera-json"));
  const waitForCameraMovement = async (field, before) => {
    try {
      await page.waitForFunction(([axis, previous]) => {
        const node = document.querySelector('[aria-label="Terrain view"][data-viewport-camera-json]');
        return node && JSON.stringify(JSON.parse(node.getAttribute("data-viewport-camera-json"))[axis]) !== JSON.stringify(previous);
      }, [field, before], { timeout: 5000 });
    } catch (error) {
      if (error.name !== "TimeoutError") throw error;
      return false;
    }
    return true;
  };
  const beforeOrbit = await readCamera();
  await terrainViewport.press("Alt+ArrowRight");
  const orbitMoved = await waitForCameraMovement("position", beforeOrbit.position);
  const afterOrbit = await readCamera();
  check("terrain: Alt+Right orbits around the same target", orbitMoved && JSON.stringify(beforeOrbit.target) === JSON.stringify(afterOrbit.target), [beforeOrbit, afterOrbit]);
  await terrainViewport.press("Alt+Shift+ArrowUp");
  const panMoved = await waitForCameraMovement("target", afterOrbit.target);
  const afterPan = await readCamera();
  check("terrain: Alt+Shift+Up pans the viewport", panMoved, [afterOrbit, afterPan]);
  await page.getByText("Top", { exact: true }).click();
  await page.waitForTimeout(1500);
  const north = () => page.evaluate(() => [...document.querySelectorAll("button")].map((node) => node.getAttribute("aria-label") ?? "").find((label) => /North up/.test(label)));
  const facing = await north();
  for (const tool of [/Raise Terrain/, /Draw Ramp/, /Roughen Terrain/]) {
    await page.getByRole("button", { name: tool }).click();
    await page.waitForTimeout(700);
    const before = await page.evaluate(() => document.querySelectorAll("canvas").length && document.body.innerText.match(/[\d.,]+ m (?:highest|lowest) point/g)?.join());
    await page.mouse.move(600, 380); await page.mouse.down(); await page.mouse.move(640, 400, { steps: 6 }); await page.mouse.move(700, 430, { steps: 6 }); await page.mouse.up();
    check(`${tool.source} saves a change`, ...(await until((text) => text.includes("Saved in this browser"), 10000)));
    check(`${tool.source} leaves the camera`, facing === (await north()), [facing, await north(), before]);
    await page.waitForTimeout(800);
  }
  await shot("terrain");
  await drop("square.asc", `ncols 200\nnrows 200\nxllcorner 2600000\nyllcorner 1200000\ncellsize 5\n${Array.from({ length: 200 }, (_, row) => Array.from({ length: 200 }, (_, column) => 500 + ((row * column) % 90)).join(" ")).join("\n")}\n`);
  check("a square grid keeps its shape", ...(await until((text) => /129 × 129/.test(text), 15000)));
  check("the grid is saved", ...(await until((text) => text.includes("Saved in this browser"), 10000)));
  await newFromFile();
  const blankTerrain = page.getByText(/This terrain has no heights yet/);
  await blankTerrain.waitFor({ timeout: 30000 });
  await page.reload();
  await blankTerrain.waitFor({ timeout: 60000 });
  await openLibrary();
  const firstBlankTerrain = await activeDocumentRow().getAttribute("data-semio-document-id");
  await library.getByRole("button", { name: "New document", exact: true }).click();
  await library.waitFor({ state: "hidden" });
  await blankTerrain.waitFor({ timeout: 30000 });
  await openLibrary();
  await waitForNewDocument(firstBlankTerrain);
  const secondBlankTerrain = await activeDocumentRow().getAttribute("data-semio-document-id");
  check("Terrain New commands create separate blank documents", Boolean(firstBlankTerrain && secondBlankTerrain && firstBlankTerrain !== secondBlankTerrain), [firstBlankTerrain, secondBlankTerrain]);
  await library.getByRole("button", { name: "Back to the document" }).click();
  const terrainInspection = page.getByRole("button", { name: "Inspection", exact: true });
  const openTerrainInspection = async () => {
    await terrainInspection.waitFor({ timeout: 60000 });
    if (await terrainInspection.getAttribute("aria-pressed") !== "true") await terrainInspection.click();
  };
  await openTerrainInspection();
  const terrainCommand = page.getByRole("button", { name: "Command", exact: true });
  if (await terrainCommand.getAttribute("aria-pressed") !== "true") await terrainCommand.click();
  await page.getByRole("tab", { name: "Document", exact: true }).click();
  await page.getByRole("button", { name: "Create Flat Grid…", exact: true }).click();
  await page.getByRole("spinbutton", { name: "Rows", exact: true }).fill("19");
  await page.getByRole("spinbutton", { name: "Columns", exact: true }).fill("23");
  await page.getByRole("treeitem", { name: /^Create Flat Grid Execute/ }).getByRole("button", { name: "Execute", exact: true }).click();
  const customDimensions = page.getByText("23 × 19", { exact: true });
  const flatElevation = page.getByText("100–100 m", { exact: true });
  await customDimensions.waitFor({ timeout: 30000 });
  await flatElevation.waitFor({ timeout: 30000 });
  check("a custom flat grid is saved", ...(await until((text) => text.includes("Saved in this browser"), 30000)));
  await page.reload();
  await openTerrainInspection();
  await customDimensions.waitFor({ timeout: 60000 });
  await flatElevation.waitFor({ timeout: 60000 });
  await openLibrary();
  check("the custom grid reopens in the same Terrain document", await activeDocumentRow().getAttribute("data-semio-document-id") === secondBlankTerrain, secondBlankTerrain);
  check("no page errors", problems.length === 0, problems);
} catch (error) {
  try { console.error("failure DOM evidence", JSON.stringify(await focusEvidence("failure"))); } catch (evidenceError) { console.error("failure DOM evidence unavailable", evidenceError); }
  await shot("failed");
  console.error(error);
  check("script", false, String(error));
} finally { await close(); }
console.log(failures.length === 0 ? "all passed" : `${failures.length} failed`);
process.exit(failures.length === 0 ? 0 : 1);
