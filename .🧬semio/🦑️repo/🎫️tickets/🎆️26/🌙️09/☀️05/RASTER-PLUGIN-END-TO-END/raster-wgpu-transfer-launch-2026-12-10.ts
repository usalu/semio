import { fileURLToPath } from "node:url";

const workflow = fileURLToPath(new URL("./wgpu-headed-editable-smoke-2026-12-09.ts", import.meta.url));
const validate = process.argv[2] === "--validate";
const program = await Bun.file(workflow).text();
const start = "try{\n const page=await setup();";
const end = "\n}catch(e){const shot=await activePage";
if (program.split(start).length !== 2 || program.split(end).length !== 2) {
  throw Error("The WGPU smoke workflow changed around its test body");
}

const transfers = String.raw`
const paletteInput = '[data-node-key="ui.search.input"]';
const initialExampleId = address.searchParams.get("example") === "emblem-study" ? "emblem-study" : "semio-demo";

async function command(page: Page, name: string) {
  const input = page.locator(paletteInput);
  if (await input.count()) {
    await input.focus();
    await page.keyboard.press("Escape");
  }
  await input.waitFor({ state: "detached", timeout: 15_000 });
  await page.bringToFront();
  await page.locator('canvas[aria-label="Semio workspace"]').first().press(modifier + "+p");
  await input.waitFor({ state: "attached", timeout: 15_000 });
  await input.fill(name);
  const expectedQuery = name.toLowerCase().replaceAll(" ", "");
  const desired = (node: any) => node.role === "option" && node.label?.startsWith(name) && node.selected === true;
  const result = await until(page, state => {
    const query = nodes(state).find(node => node.key === "ui.search.input")?.valueText ?? "";
    return query.toLowerCase().replaceAll(" ", "") === expectedQuery && nodes(state).some(desired);
  }, "Exact palette option did not become selected: " + name, 15_000);
  const option = nodes(result).find(desired)!;
  await input.focus();
  await page.keyboard.press("Enter");
  console.log("WGPU_TRANSFER_COMMAND", { label: option.label, key: option.key });
}

async function download(page: Page, action: string) {
  const [file] = await Promise.all([page.waitForEvent("download", { timeout: 90_000 }), command(page, action)]);
  const path = await file.path();
  assert(path, "Browser did not save " + action);
  const bytes = await readFile(path);
  console.log("WGPU_TRANSFER_DOWNLOAD", { action, name: file.suggestedFilename(), bytes: bytes.length });
  return { name: file.suggestedFilename(), bytes };
}

async function exportedPng(page: Page) {
  const png = await download(page, "Export PNG");
  assert.match(png.name, /\.png$/i);
  const decoded = await sharp(png.bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  console.log("WGPU_TRANSFER_PNG_DECODED", { name: png.name, bytes: png.bytes.length, width: decoded.info.width, height: decoded.info.height });
  return decoded;
}

async function upload(page: Page, action: string, file: { name: string; mimeType: string; buffer: Buffer }) {
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 90_000 }), command(page, action)]);
  const expected = action === "Import Document" ? ".semio-archive" : "png";
  assert((await chooser.element().getAttribute("accept"))?.includes(expected), "Wrong file picker for " + action);
  const element = chooser.element();
  await chooser.setFiles(file);
  console.log("WGPU_TRANSFER_UPLOAD", { action, name: file.name, bytes: file.buffer.length });
  await page.waitForFunction((input: HTMLInputElement) => !input.isConnected, element, { timeout: 60_000 });
  console.log("WGPU_TRANSFER_PICKER_RELEASED", action);
}

async function verifyExamples(page: Page) {
  const descriptor = process.argv[3];
  assert(descriptor, "Pass the retained Raster composition descriptor");
  const manifest = JSON.parse(await readFile(descriptor, "utf8")).manifest;
  const examples = manifest.examples as { id: string; label: { native: { en: string } }; artifactJson: string }[];
  const asset = process.argv[4];
  assert(asset, "Pass the retained Raster example PNG");
  const fixture = await sharp(await readFile(asset)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert(fixture.info.width > 0 && fixture.info.height > 0, "Example fixture has no pixels");
  const palette = (data: Uint8Array) => {
    const result = new Set<string>();
    for (let i = 0; i < data.length; i += 4) {
      const r = data[i]!, g = data[i + 1]!, b = data[i + 2]!;
      if (data[i + 3]! > 240 && Math.max(r, g, b) - Math.min(r, g, b) > 40)
        result.add([r, g, b].map(v => Math.floor(v / 64)).join(":"));
    }
    return result;
  };
  const expectedPalette = palette(fixture.data);
  assert(expectedPalette.size >= 2, "Example fixture has insufficient colored pixels");
  assert(examples.length > 0, "Raster advertises no examples");
  for (const example of [...examples, examples.find(item => item.id === "demo")!]) {
    assert(example, "Raster Demo example is absent");
    assert(/image=semio-emblem(?:\s|\})/.test(example.artifactJson), "Example needs an independently supplied image fixture: " + example.id);
    const id = /schema=raster\.document id=([^\s]+)/.exec(example.artifactJson)?.[1];
    assert(id, "Missing document identity for " + example.id);
    await physical(page, node => node.key === "playground.navbar.fixture", "Example picker");
    const found = await until(page, state => nodes(state).some(node => node.label === example.label.native.en && node.actionable), "Example option unavailable: " + example.id, 30_000);
    const option = nodes(found).find(node => node.label === example.label.native.en && node.actionable)!;
    if (option.windowId === "shell.chrome" && option.rect) await physical(page, node => node.key === option.key, example.label.native.en);
    else await activate(page, option.role, example.label.native.en);
    const images = (document: any): string[] => (document?.layers ?? []).flatMap((item: any) => [...(item.imageKey ? [item.imageKey] : []), ...images({ layers: item.children })]);
    const state = await until(page, state => {
      const composite = images(state.composite), navigator = images(state.navigator);
      return state.composite?.id === id && state.navigator?.id === id && composite.length > 0 && JSON.stringify(composite) === JSON.stringify(navigator) && nodes(state).some(node => node.key === "playground.navbar.fixture" && node.label === example.label.native.en);
    }, "Example did not load in both windows: " + example.id);
    const compositeImages = images(state.composite);
    assert(compositeImages.length > 0, "Example has no loaded images: " + example.id);
    assert.deepEqual(compositeImages, images(state.navigator), "Window image sources differ: " + example.id);
    const composite = await area(page, "raster-composite"), navigator = await area(page, "raster-navigator");
    const deadline = Date.now() + 30_000;
    let rendered = false;
    while (Date.now() < deadline) {
      const shared = (data: Uint8Array) => [...palette(data)].filter(color => expectedPalette.has(color)).length;
      if (shared((await pixels(page, composite)).png.data) >= 2 && shared((await pixels(page, navigator)).png.data) >= 2) { rendered = true; break; }
      await page.waitForTimeout(250);
    }
    assert(rendered, "Example pixels unavailable in both windows: " + example.id);
    console.log("WGPU_TRANSFER_EXAMPLE", JSON.stringify({ example: example.id, document: id, images: compositeImages }));
  }
}

async function importFixture() {
  const green = [23, 120, 80, 255] as const;
  if (process.env.RASTER_WGPU_PAGED !== "1") {
    return sharp({ create: {
      width: 32,
      height: 32,
      channels: 4,
      background: { r: green[0], g: green[1], b: green[2], alpha: 1 },
    } }).png({ compressionLevel: 0 }).toBuffer();
  }

  const size = 256;
  const rgba = Buffer.concat(Array.from({ length: size * size / 8 }, (_, counter) =>
    createHash("sha256").update(String(counter)).digest()));
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const offset = (y * size + x) * 4;
      if (x >= 96 && x < 160 && y >= 96 && y < 160) rgba.set(green, offset);
      else rgba[offset + 3] = 255;
    }
  }
  const image = await sharp(rgba, { raw: { width: size, height: size, channels: 4 } }).png().toBuffer();
  assert(image.length > 128 * 1024, "Expected a PNG that needs multiple scene resource pages");
  return image;
}

async function visibleGreen(page: Page, windowId: string, lower: boolean) {
  const box = await area(page, windowId);
  const decodeSrgb = (channel: number) => channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
  const encodeSrgb = (channel: number) => Math.round(255 * (channel <= 0.0031308
    ? channel * 12.92
    : 1.055 * channel ** (1 / 2.4) - 0.055));
  const accent = [255, 52, 79];
  const overlay = windowId === "raster-navigator" ? 0.12 : 0;
  const source = [23, 120, 80];
  const colors = [source.map((channel, index) =>
    encodeSrgb(channel / 255 * (1 - overlay) + decodeSrgb(accent[index]! / 255) * overlay))];
  if (lower && overlay > 0) colors.push(source.map(channel => encodeSrgb(channel / 255)));
  const deadline = Date.now() + (process.env.RASTER_WGPU_PAGED === "1" || lower ? 120_000 : 30_000);
  do {
    const { png } = await pixels(page, box);
    const matches: number[] = [];
    for (let byte = 0; byte < png.data.length; byte += 4) {
      if (png.data[byte + 3] === 255 &&
        colors.some(expected => expected.every((channel, index) => Math.abs(png.data[byte + index]! - channel) <= 3))) {
        matches.push(byte / 4);
      }
    }
    if (matches.length >= 16) {
      const sample = matches[Math.floor(matches.length * (lower ? 0.8 : 0.23))]!;
      const row = Math.floor(sample / png.width);
      const candidates = matches.filter(pixel => Math.floor(pixel / png.width) === row);
      return { x: box.x + candidates[Math.floor(candidates.length / 2)]! % png.width, y: box.y + row };
    }
    await page.waitForTimeout(250);
  } while (Date.now() < deadline);
  assert.fail(windowId + " did not display the imported RGBA color");
}

async function waitForImportedLayer(page: Page) {
  return artifactTreeRow(page, "Imported Image");
}

async function paintImported(page: Page, lower: boolean, layerId: string) {
  await activateTool(page, "v", "selectLayers");
  const point = await visibleGreen(page, "raster-composite", lower);
  const beforeSelection = (await observe(page)).chrome.actions.at(-1)?.seq ?? 0;
  await page.mouse.click(point.x, point.y);
  await until(page, state => state.chrome.actions.some(action =>
    action.seq > beforeSelection && action.action === "interactionSelect" && String(action.args).includes(layerId)),
    "Composite did not select the imported layer", 15_000);
  await activateBrush(page);
  const clip = { x: point.x - 8, y: point.y - 8, width: 16, height: 16 };
  await page.mouse.move(1, 1);
  const before = (await pixels(page, clip)).png;
  await page.mouse.move(point.x - 3, point.y);
  await page.mouse.down();
  await page.mouse.move(point.x + 3, point.y, { steps: 6 });
  await page.mouse.up();
  await page.mouse.move(1, 1);
  const deadline = Date.now() + 30_000;
  do {
    if (changed(before, (await pixels(page, clip)).png) > 0) return;
    await page.waitForTimeout(250);
  } while (Date.now() < deadline);
  assert.fail("The displayed Composite did not show the stroke");
}

async function overlaidPixels(base: Buffer, width: number, height: number, source: Buffer) {
  const { data, info } = await sharp(source).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const result = Buffer.from(base);
  const left = Math.floor((width - info.width) / 2);
  const top = Math.floor((height - info.height) / 2);
  const rowBytes = info.width * 4;
  for (let row = 0; row < info.height; row++) {
    data.copy(result, ((top + row) * width + left) * 4, row * rowBytes, (row + 1) * rowBytes);
  }
  return result;
}

async function reopenEditedArchive(page: Page) {
  const archive = await download(page, "Export Document");
  assert.match(archive.name, /\.semio-archive$/);
  assert(decodeDocumentArchiveBytes(archive.bytes), "The editable download is not a document archive");
  await page.context().close();

  const target = new URL(address);
  const freshExample = initialExampleId === "semio-demo" ? "emblem-study" : "demo";
  const freshExampleId = freshExample === "demo" ? "semio-demo" : freshExample;
  target.searchParams.set("example", freshExample);
  const fresh = await setup(target);
  await until(fresh, value => value.composite?.id === freshExampleId && value.navigator?.id === freshExampleId,
    "Fresh Raster example unavailable");
  await upload(fresh, "Import Document", { name: archive.name, mimeType: "application/octet-stream", buffer: archive.bytes });
  await visibleGreen(fresh, "raster-composite", true);
  await visibleGreen(fresh, "raster-navigator", true);
  return { fresh, archive };
}

try {
  const page = await setup();
  await until(page, value => value.composite?.id === initialExampleId && value.navigator?.id === initialExampleId,
    "The Raster example did not reach both panes");
  await verifyExamples(page);
  const archiveOnly = process.env.RASTER_WGPU_ARCHIVE_ONLY === "1";
  const demo = archiveOnly || process.env.RASTER_WGPU_IMPORT_ONLY === "1" ? undefined : await exportedPng(page);

  const source = await importFixture();
  await upload(page, "Import PNG", { name: "raster-wgpu-workflow.png", mimeType: "image/png", buffer: source });
  await visibleGreen(page, "raster-composite", false);
  await visibleGreen(page, "raster-navigator", false);
  const layerId = await (await waitForImportedLayer(page)).getAttribute("data-node-key");
  assert(layerId, "Imported layer has no identity");
  if (archiveOnly) {
    await paintImported(page, false, layerId);
    const composite = await area(page, "raster-composite");
    const painted = (await pixels(page, composite)).png.data;
    const { fresh, archive } = await reopenEditedArchive(page);
    const reopened = (await pixels(fresh, await area(fresh, "raster-composite"))).png.data;
    assert(reopened.equals(painted), "The reopened document did not restore the displayed Composite");
    await paintImported(fresh, true, layerId);
    assert.deepEqual(faults, []);
    console.log("WGPU_TRANSFER_ARCHIVE_ONLY", { input: source.length, archive: archive.bytes.length });
  } else if (!demo) {
    assert.deepEqual(faults, []);
    console.log("WGPU_TRANSFER_IMPORT_ONLY", { input: source.length });
  } else {
    const first = await exportedPng(page);
    assert.equal(first.info.width, 512);
    assert.equal(first.info.height, 512);
    assert.equal(first.info.width, demo.info.width);
    assert.equal(first.info.height, demo.info.height);
    const expected = await overlaidPixels(demo.data, demo.info.width, demo.info.height, source);
    if (!first.data.equals(expected)) {
      const firstChangedByte = first.data.findIndex((channel, index) => channel !== expected[index]);
      const offset = firstChangedByte - firstChangedByte % 4;
      console.log("WGPU_TRANSFER_PNG_MISMATCH", {
        x: offset / 4 % first.info.width,
        y: Math.floor(offset / 4 / first.info.width),
        actual: Array.from(first.data.subarray(offset, offset + 4)),
        expected: Array.from(expected.subarray(offset, offset + 4)),
      });
      assert.fail("Exported pixels differ from the centered opaque import over Demo");
    }
    console.log("WGPU_TRANSFER_PNG", { input: source.length, rgba: first.data.length });

    await paintImported(page, false, layerId);
    const edited = await exportedPng(page);
    assert(!edited.data.equals(first.data), "The paint stroke did not change exported pixels");
    if (process.env.RASTER_WGPU_PNG_ONLY === "1") {
      assert.deepEqual(faults, []);
      console.log("WGPU_TRANSFER_EDITED_PNG", {
        imported: createHash("sha256").update(first.data).digest("hex"),
        edited: createHash("sha256").update(edited.data).digest("hex"),
      });
    } else {
      const { fresh, archive } = await reopenEditedArchive(page);
      const reopened = await exportedPng(fresh);
      assert(reopened.data.equals(edited.data), "The reopened document did not restore the edited pixels");
      await paintImported(fresh, true, layerId);
      assert(!(await exportedPng(fresh)).data.equals(edited.data), "The restored document did not remain editable");
      assert.deepEqual(faults, []);
      console.log("WGPU_TRANSFER_ARCHIVE", {
        edited: createHash("sha256").update(edited.data).digest("hex"),
        reopened: createHash("sha256").update(reopened.data).digest("hex"),
        archive: archive.bytes.length,
      });
    }
  }
`;

const watchDownload = process.env.RASTER_WGPU_OBSERVE_DOWNLOAD === "1";
const routeWorker = watchDownload || Boolean(process.env.RASTER_WGPU_FRAME_WORKER_FILE);
const observations = String.raw`
 page.on("console", message => {
   if (/WGPU_EXPORT_PROBE|\[TRACE\] wgpu-shell (?:palette activate|command |dispatch command=|dispatch action=(?:importPngFile|windowResourcePage))|\[TRACE\] (?:raster export |typed-operation (?:slots|download page captured)|ui-doc paint.*(?:resource|fault)|raster import)/.test(message.text())) console.log(message.text());
 });
 await page.context().route(url => decodeURIComponent(url.pathname).includes("🎞️frame-worker.js/🟨️.js"), async route => {
   const response = await route.fetch();
   const workerFile = process.env.RASTER_WGPU_FRAME_WORKER_FILE;
   let source = workerFile ? await readFile(workerFile, "utf8") : await response.text();
   if (workerFile) console.log("WGPU_TRANSFER_WORKER_OVERRIDE", createHash("sha256").update(source).digest("hex"));
   if (process.env.RASTER_WGPU_OBSERVE_DOWNLOAD !== "1") {
     await route.fulfill({ response, body: source });
     return;
   }
   const markers = [
     ['effects.push(...leftoverFriendlyEffects(instanceId, fresh));', '{for(const t of fresh){const scan=scanTypedOperationPages(t.effects);const pages=scan.pages.map(p=>({lane:p.lane,operation:String(p.token.operation),sequence:p.token.sequence}));const frames=[];for(const e of scan.kept){if(e.tag!=="send-message"||e.val?.target?.tag!=="shell")continue;try{const f=decodeAppFrame(Uint8Array.from(e.val.payload));if(f.OperationCompleted)frames.push(String(f.OperationCompleted.operation));}catch{}}if(pages.length||frames.length)console.log("WGPU_EXPORT_PROBE_RENDER_TRANSPORT",JSON.stringify({instanceId,surfaceId,pages,frames}));}}'],
     ['const projected = await route.project(surfaceId);',
       '{if(surfaceId==="raster-composite"||surfaceId==="raster-navigator"){const q=globalThis.__wgpuExportSceneProbe??={};const revision=projected?.document?.revision;if(q[surfaceId]!==revision){q[surfaceId]=revision;console.log("WGPU_EXPORT_PROBE_SCENE",JSON.stringify({surfaceId,revision,patches:current.uiPatches.length}));}}}'],
     ['const effect = takeWgpuTypedDownload(instanceId, completion.operation);',
       'console.log("WGPU_EXPORT_PROBE_COMPLETE",JSON.stringify({instanceId,operation:String(completion.operation),download:!!effect}));'],
     ['const router = wgpuDownloadRouters.get(this.instanceId);', '{if(page.lane===9)console.log("WGPU_EXPORT_PROBE_METADATA",JSON.stringify({instanceId:this.instanceId,receiver:page.token.receiver,live:!!router,text:new TextDecoder().decode(page.payload),hex:Array.from(page.payload,v=>v.toString(16).padStart(2,"0")).join("")}));}'],
     ['router?.observeDownload(page);',
       'console.log("WGPU_EXPORT_PROBE_PAGE",JSON.stringify({instanceId:this.instanceId,lane:page.lane,operation:String(page.token.operation)}));'],
     ['const scan = scanTypedOperationPages(turn.effects);',
       '{const q=globalThis.__wgpuExportPageProbe??={count:0,frames:0};for(const p of scan.pages){q.count++;if(q.count<=100)console.log("WGPU_EXPORT_PROBE_TYPED_PAGE",JSON.stringify({instanceId:this.instanceId,lane:p.lane,operation:String(p.token.operation),generation:String(p.token.generation),sequence:p.token.sequence,attempt:p.token.attempt,bytes:p.payload.length}));}for(const e of scan.kept){if(e.tag!=="send-message")continue;q.frames++;if(q.frames>300)continue;const v=e.val??{},p=v.payload??[],head=Array.from(p).slice(0,24).map(x=>Number(x).toString(16).padStart(2,"0")).join("");let frame=null;try{const f=decodeAppFrame(Uint8Array.from(p));const [tag,body]=Object.entries(f)[0]??[];frame={tag,operation:body?.operation===undefined?null:String(body.operation),reply:body?.in_reply_to===undefined?null:String(body.in_reply_to),fault:body?.fault?.code??null};}catch{}console.log("WGPU_EXPORT_PROBE_FRAME",JSON.stringify({instanceId:this.instanceId,target:{tag:v.target?.tag??null,val:String(v.target?.val??"")},bytes:p.length,head,frame}));}}'],
     ['async function deliverWgpuSegmentedDownload(instanceId, effect, take, host, signal) {',
       'console.log("WGPU_EXPORT_PROBE_DELIVERY",JSON.stringify({instanceId,operation:effect.data,filename:effect.filename}));'],
     ['const drainTypedOperations = async (instanceId, acknowledgements = []) => {',
       'console.log("WGPU_EXPORT_PROBE_DRAIN_ENTER",JSON.stringify({instanceId,acknowledgements:acknowledgements.length,already:drainingInstances.has(instanceId)}));'],
     ['const latest = jobDrain.last ?? accepted.at(-1);',
       '{const t=globalThis.__wgpuExportDrainProbe??={turns:0};t.turns++;const status=wireTurnStatusTag(latest?.status), owes=drive.owesASettle(latest), pending=pendingAcknowledgements.has(instanceId);if(t.turns<=12||(t.turns%256===0&&t.turns<=8192))console.log("WGPU_EXPORT_PROBE_DRAIN_TURN",JSON.stringify({instanceId,turn:t.turns,status,owes,pending,frames:frames.length,submitted:wireTurnStatusTag(turn.status),submittedDeferred:turn.deferredEvents??0,submittedEffects:turn.effects.map(e=>e.tag),accepted:accepted.map(x=>({status:wireTurnStatusTag(x.status),deferred:x.deferredEvents??0,effects:x.effects.map(e=>e.tag),patches:x.uiPatches.length})),spawned:jobDrain.last?wireTurnStatusTag(jobDrain.last.status):null,nextWake:latest?.nextWake??null}));}'],
     ['const owed = drive.takeAcknowledgements();',
       'console.log("WGPU_EXPORT_PROBE_DRAIN_END",JSON.stringify({instanceId,polls:outcome.polls,stopped:outcome.stopped,nextWake:outcome.nextWake,owed:owed.length}));'],
     ['turnOutcomes.push({ instanceId, frames: outFrames });',
       'console.log("WGPU_EXPORT_PROBE_QUEUED_END",JSON.stringify({instanceId,status:wireTurnStatusTag((jobDrain.last??results.at(-1))?.status),owes:drive.owesASettle(jobDrain.last??results.at(-1)),turns:results.length,frames:outFrames.length,last:results.slice(-3).map(x=>({status:wireTurnStatusTag(x.status),deferred:x.deferredEvents??0,effects:x.effects.map(e=>e.tag),patches:x.uiPatches.length})),spawned:jobDrain.last?wireTurnStatusTag(jobDrain.last.status):null}));'],
   ];
   for (const [anchor, witness] of markers) {
     if (workerFile && anchor === "effects.push(...leftoverFriendlyEffects(instanceId, fresh));" && !source.includes(anchor)) continue;
     if (source.split(anchor).length !== 2) throw Error("Unexpected WGPU export instrumentation anchor: " + anchor);
     source = source.replace(anchor, anchor + witness);
   }
   await route.fulfill({ response, body: source });
 });
`;
const fileDoor = String.raw`
 await page.addInitScript(() => {
  const postMessage = Worker.prototype.postMessage;
  const pending = new Map<number, string>();
  Worker.prototype.postMessage = function(message: any, ...transfer: any[]) {
   if (message?.kind === "host-io-result" && pending.has(message.requestId)) {
    const op = pending.get(message.requestId);
    pending.delete(message.requestId);
    console.log("WGPU_TRANSFER_FILE_DOOR", JSON.stringify({
     op, id: message.requestId, resultBytes: message.json?.length, missing: message.json === "null", detail: message.detail,
    }));
   }
   return Reflect.apply(postMessage, this, [message, ...transfer]);
  };
  const BaseWorker = Worker;
  window.Worker = class extends BaseWorker {
   constructor(url: string | URL, options?: WorkerOptions) {
    super(url, options);
    if (!decodeURIComponent(String(url)).includes("🎞️frame-worker.js/🟨️.js")) return;
    this.addEventListener("message", (event) => {
     const message = event.data;
     if (message?.kind !== "host-io") return;
     const request = JSON.parse(message.request);
     if (!String(request.op).includes("picked")) return;
     pending.set(message.requestId, request.op);
     console.log("WGPU_TRANSFER_FILE_DOOR", JSON.stringify({
      op: request.op, id: message.requestId, accept: request.accept, start: request.start, end: request.end,
     }));
    });
   }
  };
 });
`;
const imports = 'import { createHash } from "node:crypto";\nimport { readFile } from "node:fs/promises";\nimport sharp from "sharp";\nimport { decodeDocumentArchiveBytes } from "@semio-tech/framework-os";\n';
let setup = program.slice(0, program.indexOf(start))
  .replace("async function setup(){", "async function setup(target = address){")
  .replace("page.goto(address.toString()", "page.goto(target.toString()")
  .replace(' page.on("pageerror"', ' page.on("console", m => { if (/\\[TRACE\\] (?:wgpu-shell palette activate|wgpu shell os\\.open-artifact relay failed)|archive-file\\.|documentTransfer\\./i.test(m.text())) console.log("WGPU_TRANSFER_TRACE", m.text()); });\n page.on("pageerror"');
const insertion = ' await page.addInitScript(()=>';
if (routeWorker && setup.split(insertion).length !== 2) throw Error("Unexpected WGPU export setup");
if (process.env.RASTER_WGPU_FILE_DOOR === "1") {
  if (setup.split(insertion).length !== 2) throw Error("Unexpected WGPU browser file-door setup");
  setup = setup.replace(insertion, fileDoor + insertion)
    .replace(' page.on("pageerror"', ' page.on("console", m => { if (m.text().startsWith("WGPU_TRANSFER_FILE_DOOR")) console.log(m.text()); });\n page.on("pageerror"');
}
const contents = imports + (routeWorker ? setup.replace(insertion, observations + insertion) : setup)
  + transfers + program.slice(program.indexOf(end));
new Bun.Transpiler({ loader: "ts" }).transformSync(contents);
if (validate) {
  console.log("The WGPU transfer workflow transpiles with the existing headed smoke helpers.");
} else {
  Bun.plugin({
    name: "Raster WGPU transfers",
    setup(builder) {
      builder.onLoad({ filter: /wgpu-headed-editable-smoke-2026-12-09\.ts$/ }, args =>
        args.path === workflow ? { contents, loader: "ts" } : undefined);
    },
  });
  await import(workflow);
}
