import { writeFile } from "node:fs/promises";
import { resolve, join } from "node:path";
import { pathToFileURL } from "node:url";

const load = (name: string) => import(pathToFileURL(resolve(name)).href);
const { repoPlaywrightBrowsersPath } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts");
process.env.PLAYWRIGHT_BROWSERS_PATH = repoPlaywrightBrowsersPath(process.cwd());
const { browserLaunchOptionsV1, launchBrowserV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts");
const output = join(import.meta.dirname, "🗑️generated");
const url = process.env.BIM_SMOKE_URL ?? "http://127.0.0.1:6302/?example=house";
const variant = process.env.BIM_GEOMETRY_VARIANT === "angular" ? "-angular" : "";
const modifiedWasm = Bun.file(join(output, `bim-wasm-geometry-probe${variant}.wasm`));
const server = Bun.serve({
  port: 0,
  hostname: "127.0.0.1",
  fetch: () => new Response(modifiedWasm, { headers: { "Content-Type": "application/wasm", "Access-Control-Allow-Origin": "*" } }),
});
const site = "'report-fault': exports0['31'],";
const replacement = `'report-fault': (marker, pointer) => {
  if (marker > -1000 || marker < -1210) return exports0['31'](marker, pointer);
  const memory = new DataView(memory0.buffer);
  const words = (offset, count) => offset < 1 || offset > memory.byteLength - count * 4 ? [] : Array.from({length: count}, (_, i) => memory.getUint32(offset + i * 4, true));
  const slice = (offset, length) => Array.from(new Uint8Array(memory.buffer, offset, length), value => value.toString(16).padStart(2, "0")).join("");
  const text = (offset, length) => length > 0 && length < 96 && offset > 0 && offset + length <= memory.byteLength ? new TextDecoder().decode(new Uint8Array(memory.buffer, offset, length)) : "";
  const within = (offset, length, stride) => Number.isInteger(length) && length >= 0 && length <= 32000 && (length === 0 || (offset >= 65536 && offset + length * stride <= memory.byteLength));
  const vector = (header, stride, read) => {
    const [capacity, start, length] = words(header, 3);
    if (length > capacity || !within(start, length, stride)) return null;
    return Array.from({length}, (_, index) => read(start + index * stride));
  };
  const ring = header => vector(header, 16, at => [memory.getFloat64(at, true), memory.getFloat64(at + 8, true)]);
  const regions = (address, count) => within(address, count, 24) ? Array.from({length: count}, (_, i) => {
    const start = address + i * 24;
    return { outer: ring(start), holes: vector(start + 12, 12, ring) };
  }) : null;
  const state = globalThis.__bimGeometryProbe ??= { number: 0, body: {}, args: [], unionCount: 0 };
  if (marker === -1001) {
    state.number++;
    const raw = words(pointer, 12);
    const candidates = raw.slice(0, 7).flatMap((address, i) => [raw[i + 1], raw[i - 1]].map(length => text(address, length))).filter(value => /^[a-zA-Z0-9._/-]{2,90}$/.test(value));
    state.body = { pointer, raw, candidates };
    console.debug("[BIM geometry]", JSON.stringify({ event: "faces", number: state.number, body: state.body }));
    return;
  }
  if (marker === -1100 || marker === -1200) state.args = [];
  const raw = (marker === -1108 || marker === -1205) ? undefined : words(pointer, 16);
  state.args.push({ pointer, raw });
  if (marker === -1108 || marker === -1205) {
    const event = marker === -1108 ? "region" : "run";
    if (event === "run") state.unionCount++;
    const raw = state.body.raw ?? [];
    const bodyData = raw.slice(0, 7).flatMap((address, i) => [raw[i + 1], raw[i - 1]].flatMap(length => length >= 2 && length < 16000 && address >= 65536 && address + length * 176 <= memory.byteLength ? [{ index: i, address, length, sample: slice(address, 352) }] : []));
    console.debug("[BIM geometry]", JSON.stringify({ event, number: state.number, unionCount: state.unionCount, body: state.body, args: state.args, bodyData }));
    if (event === "region") {
      const inputs = [
        regions(state.args[2].pointer, state.args[3].pointer),
        regions(state.args[4].pointer, state.args[5].pointer),
      ];
      const serial = JSON.stringify(inputs);
      for (let start = 0; start < serial.length; start += 8192) console.debug("[BIM geometry]", JSON.stringify({ event: "input", number: state.number, start, data: serial.slice(start, start + 8192) }));
    }
    if (event === "run" && state.body.candidates?.includes("w-g-bay")) {
      const inputs = vector(state.args[2].pointer, 16, operand => vector(operand, 12, ring));
      const serial = JSON.stringify(inputs);
      for (let start = 0; start < serial.length; start += 8192) console.debug("[BIM geometry]", JSON.stringify({ event: "contours", number: state.number, unionCount: state.unionCount, start, data: serial.slice(start, start + 8192) }));
    }
  }
},`;

const browser = await launchBrowserV1(browserLaunchOptionsV1());
try {
  const page = await browser.newPage();
  const messages: string[] = [];
  let geometry = 0;
  page.on("console", message => {
    const text = message.text();
    if (text.startsWith("[BIM geometry]")) {
      geometry++;
      messages.push(text);
    } else if (message.type() === "error") messages.push(text);
  });
  page.on("pageerror", error => messages.push(String(error)));
  await page.route(href => href.pathname.endsWith("/semio_hub_bim_component.core.wasm"), route => route.fulfill({ status: 307, headers: { Location: new URL("probe.wasm", server.url).href } }));
  await page.route(href => href.pathname.endsWith("/semio_hub_bim_component.js"), async route => {
    const response = await route.fetch();
    const body = await response.text();
    if (body.split(site).length !== 2) throw Error("Probe import binding did not match exactly once");
    await route.fulfill({ response, body: body.replace(site, replacement) });
  });
  const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
  if (!response?.ok()) throw Error(`Navigation returned ${response?.status()}`);
  await page.waitForTimeout(Number(process.env.BIM_GEOMETRY_DELAY ?? 22000));
  const state = await page.evaluate(() => ({ canvases: document.querySelectorAll("canvas").length, text: document.body.innerText.slice(0, 800) }));
  await writeFile(join(output, `bim-wasm-geometry-capture${variant}.json`), JSON.stringify({ state, messages }, null, 2));
  console.log(JSON.stringify({ state, geometry, last: messages.slice(-4).map(message => message.slice(0, 350)) }));
} finally {
  await browser.close();
  server.stop(true);
}
