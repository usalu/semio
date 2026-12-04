// #region 🧲️Header
// 💻️ 🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🖼️visible-content/🟦️.ts
// Specs: Shared visible-content assertions of the Play acceptance suite (dev and published release).
// Summary: Pixel census of a canvas, framework fault markers inside a pane, empty DOM window bodies and
// the SPA-fallback classification of an asset answer. Pure functions are unit-tested by `🧪️playvisiblecontent`.
// 2026 Ueli Saluz <ueli@semio-tech.com>
// #endregion 🧲️Header

// #region 🔌️Adapters
import { PNG } from "pngjs";
import ifcDemo from "../🧫️fixtures/🏗️ifc4x3/🔣️.json" with { type: "json" };

import type { Page } from "../../../🔨️modules/🧪️e2e/📦️release/🎭️fixture/🟦️.ts";
// #endregion 🔌️Adapters

type MeshDraw = Readonly<{ revision: string | null; meshId: string | null; vertices: number }>;

/** 🧱️ Confirms the current IFC demo canvas drew the authored wall rather than an unrelated or placeholder mesh. */
export function ifcDemoMeshDrawn(meshesJson: string | null, revision: string | null, draws: readonly MeshDraw[]): boolean {
  if (!meshesJson || !revision) return false;
  try {
    const meshes = JSON.parse(meshesJson) as Array<{ id: string; data: { positions: number[]; indices: number[] } | string }>;
    if (!Array.isArray(meshes)) return false;
    return meshes.some(mesh => {
      if (!draws.some(draw => draw.revision === revision && draw.meshId === mesh.id && draw.vertices >= 8)) return false;
      const { positions, indices } = typeof mesh.data === "string" ? JSON.parse(mesh.data) as { positions: number[]; indices: number[] } : mesh.data;
      if (!Array.isArray(positions) || positions.length < 24 || positions.length % 3 !== 0 || !positions.every(Number.isFinite)) return false;
      if (!Array.isArray(indices) || indices.length < 3 * ifcDemo.minimumTriangles || indices.length % 3 !== 0 || !indices.every(index => Number.isInteger(index) && index >= 0 && index < positions.length / 3)) return false;
      const [lower, upper] = ifcDemo.bounds, tolerance = ifcDemo.tolerance;
      const vertices: number[][] = [], edges = new Map<string, { count: number; direction: number }>(), areas = Array(6).fill(0) as number[];
      const identity = (point: number[]): number => {
        const found = vertices.findIndex(vertex => vertex.every((value, axis) => Math.abs(value - point[axis]!) <= tolerance));
        if (found >= 0) return found;
        vertices.push(point);
        return vertices.length - 1;
      };
      for (let i = 0; i < indices.length; i += 3) {
        const [a, b, c] = indices.slice(i, i + 3).map(index => positions.slice(3 * index, 3 * index + 3));
        const u = b!.map((value, axis) => value - a![axis]!), v = c!.map((value, axis) => value - a![axis]!);
        const area = Math.hypot(u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!) / 2;
        if (!(area > 0)) return false;
        const points = [a!, b!, c!];
        if (points.some(point => point.some((value, axis) => value < lower![axis]! - tolerance || value > upper![axis]! + tolerance))) return false;
        const face = [0, 1, 2, 3, 4, 5].find(side => points.every(point => Math.abs(point[Math.floor(side / 2)]! - (side % 2 ? upper! : lower!)[Math.floor(side / 2)]!) <= tolerance));
        if (face === undefined) return false;
        areas[face]! += area;
        const ids = points.map(identity);
        for (let edge = 0; edge < 3; edge++) {
          const from = ids[edge]!, to = ids[(edge + 1) % 3]!;
          if (from === to) return false;
          const key = `${Math.min(from, to)}:${Math.max(from, to)}`, entry = edges.get(key) ?? { count: 0, direction: 0 };
          entry.count++; entry.direction += from < to ? 1 : -1; edges.set(key, entry);
        }
      }
      if ([...edges.values()].some(edge => edge.count !== 2 || edge.direction !== 0)) return false;
      const reached = new Set([0]);
      for (let changed = true; changed;) {
        changed = false;
        for (const key of edges.keys()) {
          const [a, b] = key.split(":").map(Number);
          if (reached.has(a!) && !reached.has(b!)) { reached.add(b!); changed = true; }
          if (reached.has(b!) && !reached.has(a!)) { reached.add(a!); changed = true; }
        }
      }
      if (reached.size !== vertices.length) return false;
      const dimensions = lower!.map((value, axis) => upper![axis]! - value);
      return areas.every((area, side) => {
        const axis = Math.floor(side / 2), others = dimensions.filter((_, index) => index !== axis);
        return Math.abs(area - others[0]! * others[1]!) <= tolerance * (others[0]! + others[1]! + tolerance);
      });
    });
  } catch {
    return false;
  }
}

/** 📦️ Media, font and document paths that must be answered by a FILE. A dev server's SPA fallback happily
 * answers `GET /🖼️assets/🖼️bauteilbörse.png` with `index.html` and HTTP 200, so a missing figure looks like a
 * loaded one to everything except the eye (ticket 26/09/19 `📓️status.md`, 2026-09-22 04:10). */
export const MEDIA_ASSET_PATH = /\.(png|jpe?g|gif|webp|avif|svg|ico|bmp|glb|gltf|obj|stl|ply|3dm|mp3|mp4|webm|wav|ogg|woff2?|ttf|otf|pdf)$/i;

/** 🧩️ Code, data and style paths of the published release: a `.wasm`, `.js` or `.json` answered with
 * `index.html` is a missing module that the SPA fallback turned into a parse error. */
export const CODE_ASSET_PATH = /\.(wasm|m?js|cjs|json|css|map|webmanifest|txt|xml)$/i;

/** 🏚️ Describes an asset answered by a document (`text/html`), or `undefined` when the answer is fine. */
export function spaFallbackAnswer(url: string, contentType: string, status: number, patterns: readonly RegExp[]): string | undefined {
  if (!/^https?:/i.test(url)) return undefined;
  let pathname: string;
  try { pathname = new URL(url).pathname; } catch { return undefined; }
  let decoded: string;
  try { decoded = decodeURIComponent(pathname); } catch { decoded = pathname; }
  if (!patterns.some(pattern => pattern.test(decoded))) return undefined;
  return contentType.toLowerCase().startsWith("text/html") ? `${pathname} → ${status} ${contentType}` : undefined;
}

/** 🎨️ Counts the distinct RGB colours of the interior (the central half, every second pixel) of a PNG. The
 * inset keeps window chrome and borders out of the census. */
export function distinctInteriorColors(png: Buffer): number {
  const image = PNG.sync.read(png);
  const colors = new Set<number>();
  const inset = Math.max(1, Math.floor(Math.min(image.width, image.height) / 4));
  for (let y = inset; y < image.height - inset; y += 2) for (let x = inset; x < image.width - inset; x += 2) {
    const index = (y * image.width + x) * 4;
    colors.add((image.data[index]! << 16) | (image.data[index + 1]! << 8) | image.data[index + 2]!);
  }
  return colors.size;
}

/** 📐️ A canvas narrower than this on either edge is a decoration, not a window the reader looks at. */
export const MINIMUM_CANVAS_EDGE = 32;

/** 🚨️ The framework's own failure surfaces, each rendered by the named component:
 * `WindowFaultStatus` (`data-semio-window-fault`, plugin instance faulted), `canvas` error view
 * (`data-semio-os-shell-error`), `FaultBoundary` (`data-shell-fault-boundary`), `ErrorView`
 * (`data-slot="error-view"`), `LayeredPaneBoundary` (`data-layered-pane-error`), `ShellRouteNotFoundPage`
 * (`data-shell-route-not-found`), host bootstrap failure (`data-semio-bootstrap-status`, always `role="alert"`),
 * execution target failure (`role="alert"` variant of `data-semio-execution-target-status`), directory
 * bootstrap fault, `UnknownComponentView` (`data-unknown-component`), `MediaTransportHost` invalid state and
 * the refusal notices of Slider, Stepper and Interpreter inputs (rendered only while a refusal exists). */
export const FRAMEWORK_FAULT_SELECTOR = [
  "[data-semio-window-fault]",
  "[data-semio-os-shell-error]",
  "[data-shell-fault-boundary]",
  '[data-slot="error-view"]',
  "[data-layered-pane-error]",
  "[data-shell-route-not-found]",
  "[data-semio-bootstrap-status]",
  '[data-semio-execution-target-status][role="alert"]',
  '[data-directory-bootstrap="fault"]',
  '[data-directory-bootstrap="locale-missing"]',
  "[data-unknown-component]",
  '[data-media-state="invalid"]',
  '[data-slot="input-refusal"]',
  '[data-slot="slider-refusal"]',
  '[data-slot="stepper-refusal"]',
].join(", ");

/** 🚨️ Names every framework fault surface mounted inside the pane, with its text, or an empty list. */
export async function readFrameworkFaults(page: Page, variant: string): Promise<readonly string[]> {
  return page.evaluate(({ id, selector }) => {
    const pane = document.querySelector(`[data-layered-pane="${id}"]`);
    if (!pane) return [];
    return [...pane.querySelectorAll(selector)].map(element => {
      const marker = element.getAttributeNames().find(name => name.startsWith("data-")) ?? element.tagName.toLowerCase();
      return `${marker}: ${(element.textContent ?? "").trim().slice(0, 200)}`;
    });
  }, { id: variant, selector: FRAMEWORK_FAULT_SELECTOR });
}

/** 🕳️ Names every visible DOM window body of the pane that shows neither text nor `minimumElements`
 * elements and holds no canvas. Windows that mount a retained 3D/raster surface are judged by their own
 * witness and canvas census; windows with no layout box (inactive tabs) are not visible and are skipped. */
export async function readEmptyDomWindows(page: Page, variant: string, minimumElements: number): Promise<readonly string[]> {
  return page.evaluate(({ id, minimum }) => {
    const pane = document.querySelector(`[data-layered-pane="${id}"]`);
    if (!pane) return [];
    const area = (element: Element): number => { const box = element.getBoundingClientRect(); return box.width * box.height; };
    const empty: string[] = [];
    [...pane.querySelectorAll('[data-slot="window-body"]')].forEach((body, index) => {
      if (area(body) === 0 || body.querySelector("canvas") || body.querySelector("[data-meshes-json], [data-instances-json], [data-layers-json], [data-assets-json]")) return;
      const content = body.querySelector(':scope > [data-slot="pane-host-root"]');
      if (!content || area(content) === 0) { empty.push(`(window body ${index}) mounted no visible content host`); return; }
      const clone = content.cloneNode(true) as HTMLElement;
      clone.querySelectorAll('[data-slot="pane-host"], [role="status"][aria-busy="true"], [hidden], [aria-hidden="true"]').forEach(element => element.remove());
      const text = (clone.textContent ?? "").trim().length, elements = clone.querySelectorAll("*").length;
      if (text === 0 && elements < minimum) empty.push(`(window body ${index}) ${text} content characters, ${elements} content elements`);
    });
    return empty;
  }, { id: variant, minimum: minimumElements });
}

/** 🖼️ Distinct interior colours per visible canvas of the pane, largest first. An empty list means the pane
 * mounts no canvas and owes no pixel census. */
export async function censusPaneCanvases(page: Page, variant: string): Promise<readonly { readonly index: number; readonly colors: number }[]> {
  const pane = page.locator(`[data-layered-pane="${variant}"]`);
  const sizes = await pane.locator("canvas").evaluateAll((canvases, edge) => canvases.map((canvas, index) => {
    const box = canvas.getBoundingClientRect(), style = getComputedStyle(canvas);
    return { index, area: style.visibility === "hidden" || style.display === "none" || box.width < edge || box.height < edge ? 0 : box.width * box.height };
  }), MINIMUM_CANVAS_EDGE);
  const census: { index: number; colors: number }[] = [];
  for (const { index } of sizes.filter(size => size.area > 0).sort((a, b) => b.area - a.area)) census.push({ index, colors: distinctInteriorColors(await pane.locator("canvas").nth(index).screenshot()) });
  return census;
}

/** ⏳️ Polls the canvas census until some canvas is non-uniform (at least `minimumColors` distinct colours) or
 * the deadline passes. Returns `undefined` when the pane mounts no canvas, otherwise the final census. */
export async function awaitNonUniformCanvas(page: Page, variant: string, minimumColors: number, deadlineMs: number, pollMs: number): Promise<{ readonly painted: boolean; readonly census: readonly { readonly index: number; readonly colors: number }[] } | undefined> {
  const deadline = Date.now() + deadlineMs;
  let census = await censusPaneCanvases(page, variant);
  if (census.length === 0) return undefined;
  while (!census.some(row => row.colors >= minimumColors) && Date.now() < deadline) {
    await page.waitForTimeout(pollMs);
    census = await censusPaneCanvases(page, variant);
    if (census.length === 0) return undefined;
  }
  return { painted: census.some(row => row.colors >= minimumColors), census };
}
