/** 🔍️ Browser layout and frame-time check of the Flow canvas.
 *
 * `repo tools exec --light bun -- <ticket>/canvas-layout-check.ts <playground origin> [--select=slider] [--only=layout|frames]`
 * `repo tools exec --light bun -- <ticket>/canvas-layout-check.ts --self-test` */
import { mkdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import type { Page } from "playwright";
import fixture from "../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🧫️fixtures/🌊️flow/🔣️.json" with { type: "json" };

const repository = resolve(import.meta.dir, "../../../../../../..");
const flags = new Map(process.argv.slice(2).filter((entry) => entry.startsWith("--")).map((entry) => [entry.slice(2).split("=")[0]!, entry.split("=")[1] ?? ""]));
const address = process.argv.slice(2).find((entry) => !entry.startsWith("--"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(repository, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = (await import(join(repository, "node_modules/playwright/index.mjs"))) as typeof import("playwright");

const LEVELS = { minimap: 0.25, overview: 0.5, compact: 0.7, normal: 1.1, detail: 2, micro: 3.5 } as const;
const FRAME_BUDGET_MS = 1000 / 60;
const LARGE_GRAPH = 2000;
const output = join(import.meta.dir, "🗑️generated", "layout-check");

type Finding = { kind: string; node: string; detail: string };
type Frames = { samples: number; median: number; p95: number; max: number; paints: number };

/** 🪤️ Records what every 2D canvas actually wrote since it was last cleared. */
function recordText(): void {
  const proto = CanvasRenderingContext2D.prototype;
  const { fillText, clearRect } = proto;
  proto.fillText = function (text: string, x: number, y: number, ...rest: [number?]) {
    const canvas = this.canvas as HTMLCanvasElement & { drawn?: Map<string, unknown> };
    (canvas.drawn ??= new Map()).set(`${text}@${Math.round(x)},${Math.round(y)}`, { fill: this.fillStyle, alpha: this.globalAlpha, font: this.font });
    return fillText.call(this, text, x, y, ...rest);
  };
  proto.clearRect = function (x: number, y: number, width: number, height: number) {
    const canvas = this.canvas as HTMLCanvasElement & { drawn?: Map<string, unknown>; paints?: number };
    if (x === 0 && y === 0) {
      canvas.drawn?.clear();
      canvas.paints = (canvas.paints ?? 0) + 1;
    }
    return clearRect.call(this, x, y, width, height);
  };
}

/** 🧾️ Judges the painted frame of one graph surface against the layout rules. */
async function inspect(page: Page, surface: string, selected: string | null): Promise<{ zoom: number; rows: number; findings: Finding[] }> {
  const picture = (await page.screenshot({ scale: "css" })).toString("base64");
  return page.evaluate(
    async ({ surface, selected, picture }) => {
      type Rect = { x: number; y: number; w: number; h: number };
      type Row = { key: string; id: string; role: string; text: string; x: number; y: number; w: number; h: number; px: number; align: "left" | "center" | "right"; opacity: number; level: string; ghost: boolean };
      const host = document.querySelector<HTMLElement>(surface)!;
      const canvas = [...host.querySelectorAll("canvas")].find((entry) => "dagLayoutProbe" in entry) as HTMLCanvasElement & { dagLayoutProbe: { frame: string; entity: (domain: string, id: string) => unknown }; drawn?: Map<string, { fill: string; alpha: number; font: string }> };
      if (!canvas) throw Error("No painted label canvas publishes dagLayoutProbe");
      const frame = JSON.parse(canvas.dagLayoutProbe.frame) as { camera: { x: number; y: number; zoom: number }; labels: Row[]; minimapWidget?: { x?: number; y?: number; width?: number; height?: number } | null };
      const bounds = canvas.getBoundingClientRect();
      const findings: Finding[] = [];
      const add = (kind: string, node: string, detail: string) => findings.push({ kind, node, detail });
      await document.fonts.load("14px MapLabelSans");
      const nodes = new Map<string, Rect>();
      for (const id of new Set([...frame.labels.map((row) => row.id), ...(selected ? [selected] : [])])) {
        let value = canvas.dagLayoutProbe.entity("node", id) as string | { result: Promise<string> };
        if (typeof value !== "string") value = await value.result;
        const rect = (JSON.parse(value || "{}") as { rect?: number[] }).rect;
        if (rect) nodes.set(id, { x: rect[0]!, y: rect[1]!, w: rect[2]!, h: rect[3]! });
      }
      const meet = (a: Rect, b: Rect, slack = 0.5) => Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x) > slack && Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y) > slack;
      const minimap: Rect | null = frame.minimapWidget?.width ? { x: frame.minimapWidget.x!, y: frame.minimapWidget.y!, w: frame.minimapWidget.width, h: frame.minimapWidget.height! } : null;
      const texts = new Set(["title", "port", "value", "type", "summary", "error", "control"]);
      const measure = document.createElement("canvas").getContext("2d")!;
      measure.fontKerning = "none";
      const image = new Image();
      image.src = `data:image/png;base64,${picture}`;
      await image.decode();
      const pixels = Object.assign(document.createElement("canvas"), { width: image.width, height: image.height }).getContext("2d", { willReadFrequently: true })!;
      pixels.drawImage(image, 0, 0);
      const luminance = ([r, g, b]: number[]) => [r!, g!, b!].map((channel) => channel / 255).map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)).reduce((sum, c, index) => sum + c * [0.2126, 0.7152, 0.0722][index]!, 0);
      const rgba = (color: string) => {
        const probe = Object.assign(document.createElement("canvas"), { width: 1, height: 1 }).getContext("2d", { willReadFrequently: true })!;
        probe.fillStyle = color;
        probe.fillRect(0, 0, 1, 1);
        return [...probe.getImageData(0, 0, 1, 1).data];
      };
      const background = (box: Rect) => {
        const data = pixels.getImageData(Math.max(0, Math.floor(bounds.x + box.x)), Math.max(0, Math.floor(bounds.y + box.y)), Math.max(1, Math.ceil(box.w)), Math.max(1, Math.ceil(box.h))).data;
        const counts = new Map<string, number>();
        for (let at = 0; at < data.length; at += 4) counts.set(`${data[at]},${data[at + 1]},${data[at + 2]}`, (counts.get(`${data[at]},${data[at + 1]},${data[at + 2]}`) ?? 0) + 1);
        return [...counts].sort((a, b) => b[1] - a[1])[0]![0].split(",").map(Number);
      };
      const boxes: { row: Row; box: Rect }[] = [];
      for (const row of frame.labels) {
        const x = (row.x - frame.camera.x) * frame.camera.zoom + bounds.width / 2;
        const y = (row.y - frame.camera.y) * frame.camera.zoom + bounds.height / 2;
        const written = texts.has(row.role) && row.text !== "";
        let width = row.w;
        if (written) {
          measure.font = `${row.px}px MapLabelSans, sans-serif`;
          width = measure.measureText(row.text).width;
        }
        const shift = row.align === "left" ? 0 : row.align === "center" ? 0.5 : 1;
        const outer: Rect = { x: x - row.w * shift, y: y - row.h / 2, w: row.w, h: row.h };
        const box: Rect = written && row.role !== "control" ? { x: x - width * shift, y: outer.y, w: width, h: row.h } : outer;
        if (!meet(box, { x: 0, y: 0, w: bounds.width, h: bounds.height }, 0) || (minimap && x >= minimap.x && x <= minimap.x + minimap.w && y >= minimap.y && y <= minimap.y + minimap.h)) continue;
        const name = `${row.role} "${row.text}" (${row.key}, ${row.level})`;
        boxes.push({ row, box });
        const node = nodes.get(row.id);
        if (node && (box.x < node.x - 1 || box.y < node.y - 1 || box.x + box.w > node.x + node.w + 1 || box.y + box.h > node.y + node.h + 1)) add("outside-node", row.id, name);
        if (!written) continue;
        if (row.px < 11 || row.px > 20) add("text-size", row.id, `${name} is ${row.px}px`);
        if (row.role !== "control" && Math.abs(width - row.w) > 1) add("width-mismatch", row.id, `${name} measures ${width.toFixed(1)}, published ${row.w.toFixed(1)}`);
        const drawn = canvas.drawn?.get(`${row.text}@${Math.round(x)},${Math.round(y)}`);
        if (!drawn) {
          add("not-drawn", row.id, name);
          continue;
        }
        const size = Number(/([\d.]+)px/.exec(drawn.font)?.[1]);
        if (Math.abs(size - row.px) > 0.1) add("drawn-size", row.id, `${name} drawn at ${size}px`);
        if (row.opacity < 1 || row.ghost) continue;
        const under = background(box);
        const ink = rgba(drawn.fill);
        const alpha = (ink[3]! / 255) * drawn.alpha;
        const [high, low] = [luminance(under.map((channel, index) => ink[index]! * alpha + channel * (1 - alpha))), luminance(under)].sort((a, b) => b - a);
        const ratio = (high! + 0.05) / (low! + 0.05);
        if (ratio < 4.5) add("contrast", row.id, `${name} is ${ratio.toFixed(2)}:1`);
      }
      for (let first = 0; first < boxes.length; first++) {
        for (let second = first + 1; second < boxes.length; second++) {
          const a = boxes[first]!;
          const b = boxes[second]!;
          if (a.row.key === b.row.key || a.row.opacity < 1 || b.row.opacity < 1 || !meet(a.box, b.box)) continue;
          add("overlap", a.row.id, `${a.row.key} overlaps ${b.row.key}`);
        }
      }
      const node = selected ? nodes.get(selected) : null;
      if (node) {
        if (minimap && meet(node, minimap)) add("control-covers-selection", selected!, "minimap");
        const covering = new Set<string>();
        for (let column = 0; column <= 8; column++) {
          for (let line = 0; line <= 8; line++) {
            const hit = document.elementFromPoint(bounds.x + node.x + (node.w * (column + 0.5)) / 9, bounds.y + node.y + (node.h * (line + 0.5)) / 9);
            if (!hit || hit === host || hit.tagName === "CANVAS" || hit.contains(host) || hit.closest("[role=slider], [data-slot=slider]")) continue;
            covering.add(`${hit.tagName.toLowerCase()} ${hit.getAttribute("data-testid") ?? hit.getAttribute("aria-label") ?? (hit.textContent ?? "").slice(0, 40)}`);
          }
        }
        for (const element of covering) add("control-covers-selection", selected!, element);
      }
      return { zoom: frame.camera.zoom, rows: boxes.length, findings };
    },
    { surface, selected, picture },
  );
}

/** ⏱️ Animation-frame intervals while the view is panned and zoomed by one wheel event per frame. */
async function measureFrames(page: Page, target: string): Promise<Frames> {
  return page.evaluate(async (target) => {
    const element = document.querySelector<HTMLElement>(target)!;
    const bounds = element.getBoundingClientRect();
    const canvases = () => [...document.querySelectorAll("canvas")].reduce((sum, canvas) => sum + ((canvas as HTMLCanvasElement & { paints?: number }).paints ?? 0), 0);
    const frame = () => new Promise<number>((done) => requestAnimationFrame(done));
    const paintsBefore = canvases();
    const intervals: number[] = [];
    let last = await frame();
    for (let step = 0; step < 240; step++) {
      const zooming = step % 120 >= 60;
      element.dispatchEvent(new WheelEvent("wheel", { bubbles: true, cancelable: true, clientX: bounds.x + bounds.width / 2, clientY: bounds.y + bounds.height / 2, ctrlKey: zooming, deltaX: zooming ? 0 : (step % 60 < 30 ? 1 : -1) * 23.5, deltaY: (step % 60 < 30 ? 1 : -1) * (zooming ? 4.5 : 17.5) }));
      const now = await frame();
      intervals.push(now - last);
      last = now;
    }
    const sorted = [...intervals].sort((a, b) => a - b);
    const at = (share: number) => Math.round(sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * share))]! * 10) / 10;
    return { samples: sorted.length, median: at(0.5), p95: at(0.95), max: at(1), paints: canvases() - paintsBefore };
  }, target);
}

const zoomOf = (page: Page, surface: string) =>
  page.evaluate((surface) => {
    const canvas = [...document.querySelectorAll<HTMLCanvasElement>(`${surface} canvas`)].find((entry) => "dagLayoutProbe" in entry) as HTMLCanvasElement & { dagLayoutProbe: { frame: string } };
    return (JSON.parse(canvas.dagLayoutProbe.frame) as { camera: { zoom: number } }).camera.zoom;
  }, surface);

/** 🔭️ Zooms about the middle of the gesture canvas with Ctrl + wheel until the published zoom reaches `wanted`. */
async function zoomTo(page: Page, surface: string, wanted: number): Promise<number> {
  const bounds = (await page.locator(`${surface} [data-gesture-surface]`).boundingBox())!;
  await page.mouse.move(bounds.x + bounds.width / 2, bounds.y + bounds.height / 2);
  let perPixel = 0.01;
  let zoom = await zoomOf(page, surface);
  for (let step = 0; step < 60 && Math.abs(Math.log(zoom / wanted)) > 0.08; step++) {
    const delta = Math.max(-60, Math.min(60, -Math.log(wanted / zoom) / perPixel));
    await page.keyboard.down("Control");
    await page.mouse.wheel(0, delta);
    await page.keyboard.up("Control");
    await page.waitForTimeout(120);
    const next = await zoomOf(page, surface);
    if (Math.abs(Math.log(next / zoom)) > 1e-4) perPixel = Math.min(0.05, Math.max(0.001, Math.abs(Math.log(next / zoom) / delta)));
    zoom = next;
  }
  await page.waitForTimeout(600);
  return zoom;
}

/** 🎯️ Moves keyboard focus round the nodes until `id` has it, which also brings it into view. */
async function focusNode(page: Page, surface: string, id: string): Promise<void> {
  const host = page.locator(surface);
  await host.focus();
  for (let step = 0; step < 64; step++) {
    await host.press(fixture.inspection.focusKey);
    await page.waitForTimeout(50);
    if ((await host.getAttribute("data-diagram-focused-node")) === id) return;
  }
  throw Error(`Keyboard focus never reached node ${id}`);
}

/** 📋️ A fragment of `count` adders in a grid, each fed twice by its left neighbour. */
function largeFragment(count: number): string {
  const nodes = Array.from({ length: count }, (_, at) => ({ id: `n${at}`, kind: "neuron", label: "neuron", params: [{ key: "neuronKind", value: "math.add" }, { key: "params", value: "{}" }], position: { x: (at % 50) * 200, y: Math.floor(at / 50) * 120 } }));
  const edges = nodes.flatMap((node, at) => (at % 50 === 0 ? [] : ["a", "b"].map((port) => ({ id: `e${at}${port}`, from: { node: `n${at - 1}`, port: "sum" }, to: { node: node.id, port }, kind: "data" }))));
  return JSON.stringify({ schema: "s.flow.clipboard", nodes, edges });
}

async function checkPlayground(origin: URL): Promise<boolean> {
  if (!["127.0.0.1", "localhost"].includes(origin.hostname)) throw Error("A local Flow playground address is required");
  origin.searchParams.set("example", "demo");
  const surface = `[data-surface-id="${fixture.surface}"][data-host-snapshot-json]`;
  const selected = flags.get("select") || fixture.slider.id;
  const only = flags.get("only") || "";
  const report: unknown[] = [];
  let failed = 0;
  await mkdir(output, { recursive: true });
  const gpu = ["--enable-unsafe-webgpu", "--use-angle=metal", "--enable-gpu"];
  const browser = await chromium.launch({ args: gpu });
  try {
    if (only !== "frames") {
      for (const locale of ["en-US", "de-DE"]) {
        for (const colorScheme of ["light", "dark"] as const) {
          const context = await browser.newContext({ locale, colorScheme, viewport: { width: 1440, height: 900 } });
          await context.addInitScript(recordText);
          const page = await context.newPage();
          await page.goto(origin.href, { waitUntil: "domcontentloaded", timeout: 90_000 });
          await page.locator(surface).waitFor({ timeout: 90_000 });
          await page.waitForTimeout(3_000);
          const dark = await page.evaluate(() => document.documentElement.classList.contains("dark"));
          await focusNode(page, surface, selected);
          await page.locator(surface).press(fixture.inspection.selectKey);
          for (const [level, wanted] of Object.entries(LEVELS)) {
            const name = `${locale}-${colorScheme}-${level}`;
            await zoomTo(page, surface, wanted);
            const bounds = (await page.locator(`${surface} [data-gesture-surface]`).boundingBox())!;
            await page.mouse.move(bounds.x + bounds.width / 2, bounds.y + bounds.height / 2);
            await page.mouse.wheel(-bounds.width * 0.4, -bounds.height * 0.4);
            await page.waitForTimeout(300);
            await focusNode(page, surface, selected);
            await page.waitForTimeout(600);
            await page.screenshot({ path: join(output, `${name}.png`) });
            const result = await inspect(page, surface, selected);
            if (dark !== (colorScheme === "dark")) result.findings.push({ kind: "theme-not-applied", node: "", detail: `asked for ${colorScheme}` });
            if (Math.abs(Math.log(result.zoom / wanted)) > 0.15) result.findings.push({ kind: "zoom-not-reached", node: "", detail: `wanted ${wanted}, at ${result.zoom}` });
            if (result.rows === 0 && level !== "minimap" && level !== "overview") result.findings.push({ kind: "empty-frame", node: "", detail: "no rows in view" });
            report.push({ name, ...result });
            failed += result.findings.length;
            const kinds = Object.entries(Object.groupBy(result.findings, (finding) => finding.kind)).map(([kind, list]) => `${kind} ${list!.length}`);
            console.log(`${name}: zoom ${result.zoom.toFixed(2)}, ${result.rows} rows, ${kinds.join(", ") || "clean"}`);
          }
          await context.close();
        }
      }
    }
    if (only !== "layout") {
      const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, permissions: ["clipboard-read", "clipboard-write"] });
      await context.addInitScript(recordText);
      const page = await context.newPage();
      await page.goto(origin.href, { waitUntil: "domcontentloaded", timeout: 90_000 });
      await page.locator(surface).waitFor({ timeout: 90_000 });
      await page.waitForTimeout(3_000);
      await page.evaluate((text) => navigator.clipboard.writeText(text), largeFragment(LARGE_GRAPH));
      await page.locator(surface).focus();
      await page.keyboard.press("ControlOrMeta+v");
      await page.waitForFunction(
        ({ surface, count }) => (JSON.parse(document.querySelector(surface)?.getAttribute("data-host-snapshot-json") ?? "{}").widgets?.length ?? 0) >= count,
        { surface, count: LARGE_GRAPH },
        { timeout: 180_000 },
      );
      const renderer = await page.evaluate(() => {
        const gl = document.createElement("canvas").getContext("webgl2");
        const info = gl?.getExtension("WEBGL_debug_renderer_info");
        return info ? String(gl!.getParameter(info.UNMASKED_RENDERER_WEBGL)) : "unknown";
      });
      for (const wanted of [0.25, 1.1]) {
        await zoomTo(page, surface, wanted);
        const frames = await measureFrames(page, `${surface} [data-gesture-surface]`);
        const slow = frames.p95 > FRAME_BUDGET_MS * 1.2 || frames.paints === 0;
        if (slow) failed++;
        report.push({ name: `frames-${LARGE_GRAPH}-at-${wanted}`, renderer, ...frames });
        console.log(`frames, ${LARGE_GRAPH} nodes at zoom ${wanted} on ${renderer}: median ${frames.median} ms, p95 ${frames.p95} ms, max ${frames.max} ms, ${frames.paints} paints${slow ? " — OVER BUDGET" : ""}`);
      }
      await context.close();
    }
  } finally {
    await browser.close();
    await writeFile(join(output, "report.json"), JSON.stringify(report, null, 1));
  }
  console.log(`${failed} finding(s); pictures and report.json in ${output}`);
  return failed === 0;
}

/** 🧨️ A page with one deliberate fault per node, so the check proves it finds each and leaves the clean node alone. */
async function selfTest(): Promise<boolean> {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ viewport: { width: 800, height: 600 } });
    await page.addInitScript(recordText);
    await page.route("http://self.test/", (route) => route.fulfill({ contentType: "text/html", body: `<body style="margin:0;background:#fff"><div id="surface" style="position:relative;width:800px;height:600px"><canvas data-gesture-surface width="800" height="600" style="position:absolute;inset:0"></canvas><canvas id="labels" width="800" height="600" style="position:absolute;inset:0;pointer-events:none"></canvas><button data-testid="floating" style="position:absolute;left:600px;top:440px;width:60px;height:40px">x</button></div></body>` }));
    await page.goto("http://self.test/");
    await page.evaluate(() => {
      const canvas = document.querySelector<HTMLCanvasElement>("#labels")!;
      const context = canvas.getContext("2d")!;
      const nodes: Record<string, number[]> = {};
      const labels: Record<string, unknown>[] = [];
      const node = (id: string, x: number, y: number) => (nodes[id] = [x, y, 160, 80]);
      const row = (id: string, key: string, x: number, y: number, change: { px?: number; color?: string; extra?: number; draw?: boolean } = {}) => {
        const px = change.px ?? 14;
        const text = `${key} text`;
        context.font = `${px}px MapLabelSans, sans-serif`;
        context.fontKerning = "none";
        context.textBaseline = "middle";
        context.fillStyle = change.color ?? "#000000";
        const width = context.measureText(text).width;
        if (change.draw !== false) context.fillText(text, x, y);
        labels.push({ key, id, role: "title", text, x: x - 400, y: y - 300, w: width + (change.extra ?? 0), h: px * 1.2, px, align: "left", tone: "primary", opacity: 1, level: "normal", ghost: false });
      };
      node("clean", 20, 20);
      row("clean", "clean", 30, 40);
      node("overlap", 220, 20);
      row("overlap", "first", 230, 40);
      row("overlap", "second", 240, 44);
      node("small", 420, 20);
      row("small", "small", 430, 40, { px: 9 });
      node("large", 620, 20);
      row("large", "large", 630, 50, { px: 24 });
      node("outside", 20, 140);
      row("outside", "outside", 150, 160);
      node("faint", 220, 140);
      row("faint", "faint", 230, 160, { color: "#bbbbbb" });
      node("wide", 420, 140);
      row("wide", "wide", 430, 160, { extra: 12 });
      node("missing", 620, 140);
      row("missing", "missing", 630, 160, { draw: false });
      node("button", 560, 420);
      node("map", 40, 420);
      Object.assign(canvas, { dagLayoutProbe: { frame: JSON.stringify({ camera: { x: 0, y: 0, zoom: 1 }, labels, minimapWidget: { x: 0, y: 400, width: 100, height: 100 } }), entity: (_: string, id: string) => JSON.stringify({ rect: nodes[id] }) } });
    });
    const found = [...(await inspect(page, "#surface", "button")).findings, ...(await inspect(page, "#surface", "map")).findings.filter((finding) => finding.node === "map")].map((finding) => `${finding.node}:${finding.kind}`);
    const wanted = ["overlap:overlap", "small:text-size", "large:text-size", "outside:outside-node", "faint:contrast", "wide:width-mismatch", "missing:not-drawn", "button:control-covers-selection", "map:control-covers-selection"];
    const missed = wanted.filter((entry) => !found.includes(entry));
    const extra = [...new Set(found)].filter((entry) => !wanted.includes(entry));
    const fast = await measureFrames(page, "[data-gesture-surface]");
    await page.evaluate(() => document.querySelector("[data-gesture-surface]")!.addEventListener("wheel", () => { const until = performance.now() + 45; while (performance.now() < until); }));
    const slow = await measureFrames(page, "[data-gesture-surface]");
    const timed = fast.p95 <= FRAME_BUDGET_MS * 1.2 && slow.p95 > 40;
    console.log(`self-test faults: ${wanted.length - missed.length}/${wanted.length} found, ${extra.length} false; missed [${missed}], false [${extra}]`);
    console.log(`self-test frames: idle p95 ${fast.p95} ms, loaded p95 ${slow.p95} ms, ${timed ? "told apart" : "NOT told apart"}`);
    return missed.length === 0 && extra.length === 0 && timed;
  } finally {
    await browser.close();
  }
}

if (!flags.has("self-test") && !address) throw Error("Give the Flow playground address or --self-test");
process.exit((await (flags.has("self-test") ? selfTest() : checkPlayground(new URL(address!)))) ? 0 : 1);
