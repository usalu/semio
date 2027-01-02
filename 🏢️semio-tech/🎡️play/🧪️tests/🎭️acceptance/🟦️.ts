// #region 🧲️Header
// 💻️ 🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🟦️.ts
// Specs: End-to-end acceptance coverage for every Play editor, curated example command and viewer round trip.
// Summary: The overview must list one card per authored pane. Then, for every pane, deep-links to
// `/#<paneId>` (which boots exactly that pane immediately), waits for its own `FrameworkOsShell` to report
// an outcome through the per-shell `data-shell-ready`/`data-shell-error`/`data-shell-not-found` beacon,
// requires "ready", lets the boot example announcement settle, requires the pane's error boundary to stay
// silent and fails on any page error, console error, HTTP error or refused input. It then requires VISIBLE
// content: the curated example's own rendered label in the pane's chrome, and a main window that actually
// paints — a non-uniform pixel census of the largest canvas, or a non-empty main region for a DOM window.
// Across the whole run no asset request may be answered by the SPA fallback. The overview button must
// return to the overview after exercising its example catalogue and switching viewer/editor roles.
// 2026 Ueli Saluz <ueli@semio-tech.com>
// #endregion 🧲️Header

// #region 🔌️Adapters
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Locator } from "@playwright/test";
import { PNG } from "pngjs";
import { unzipSync, zipSync } from "fflate";
import Ajv2020 from "ajv/dist/2020.js";
import { awaitBeacon, clickCommandRow, clickUncovered, dismissIntroduction, unfoldActionsRail } from "@semio-tech/framework-os-dev/testing/program-matrix";
import { detailsControlSelector, detailsRowId } from "../../../../✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🏃️browser/🎯️details/🟦️.ts";
import ifcWorkflow from "./🧫️fixtures/🏗️ifc/🔣️.json" with { type: "json" };
import { nativeIfcTransfers } from "./ifc-file-transfers.ts";
import selectedNameWorkflow from "./🧫️fixtures/🏗️ifc/selected-name.json" with { type: "json" };
import { selectedNameStepEditV1 } from "./🧫️fixtures/🏗️ifc/selected-name.ts";
import officialColumnName from "./🧫️fixtures/🏗️ifc/official-column-name.json" with { type: "json" };
import { replaceOfficialColumnNameV1 } from "./🧫️fixtures/🏗️ifc/official-column-name.ts";
import generation3dWorkflow from "./🧫️fixtures/🧊️generation3d/🔣️.json" with { type: "json" };
import flowWorkflow from "./🧫️fixtures/🌊️flow/🔣️.json" with { type: "json" };
import { fileURLToPath } from "node:url";
import { resolveLabelV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🏷️labels/🟦️.ts";
import { productLabelCataloguesV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🏷️catalogues/🟦️.ts";
import formsWorkflow from "./🧫️fixtures/📋️forms/🔣️.json" with { type: "json" };
import formsWorkflowSchema from "./🧫️fixtures/📋️forms/🧬️schema/🔣️.json" with { type: "json" };
import cancellationWorkflow from "./🧫️fixtures/📋️forms/🌐️cancellation.json" with { type: "json" };
import cancellationWorkflowSchema from "./🧫️fixtures/📋️forms/🌐️cancellation.schema.json" with { type: "json" };

import { expect, test, type Page } from "../../🔨️modules/🧪️e2e/📦️release/🎭️fixture/🟦️.ts";
import { awaitNonUniformCanvas, CODE_ASSET_PATH, distinctInteriorColors, ifcDemoMeshDrawn, MEDIA_ASSET_PATH, readEmptyDomWindows, readFrameworkFaults, spaFallbackAnswer } from "./🖼️visible-content/🟦️.ts";
// #endregion 🔌️Adapters

const validateFormsWorkflow = new Ajv2020({ strict: true }).compile(formsWorkflowSchema);
if (!validateFormsWorkflow(formsWorkflow)) throw new Error(`Invalid Forms browser scenario: ${JSON.stringify(validateFormsWorkflow.errors)}`);
const validateCancellationWorkflow = new Ajv2020({ strict: true }).compile(cancellationWorkflowSchema);
if (!validateCancellationWorkflow(cancellationWorkflow)) throw new Error(`Invalid Forms cancellation scenario: ${JSON.stringify(validateCancellationWorkflow.errors)}`);

/** ⌨️ Replaces an editor value through the attached real session and waits for its authored echo. */
async function replaceEditorText(page: Page, editor: ReturnType<Page["locator"]>, value: string): Promise<void> {
  await expect(editor.locator("..")).toHaveAttribute("data-text-editor-ready", "true");
  await editor.focus();
  await editor.press("ControlOrMeta+A");
  if (value.length === 0) await editor.press("Backspace");
  else await page.keyboard.insertText(value);
  await expect(editor).toHaveValue(value);
}

/** 📝️ Authors a real catalogue question and edits its complete paged source through the visible control. */
async function authorFormsFlow(page: Page, scope: ReturnType<Page["locator"]>, kind: string, source: string, label: string): Promise<string> {
  const builder = scope.locator("[data-surface-id=\"forms.play.blueprint\"]");
  await builder.locator("[data-block-id=\"name\"] button[aria-pressed]").click();
  const cards = builder.locator("[data-block-id]"), before = await cards.evaluateAll(elements => elements.map(element => element.getAttribute("data-block-id")));
  await builder.locator(`[data-block-kind="${kind}"]`).click();
  await expect(cards).toHaveCount(before.length + 1);
  const id = (await cards.evaluateAll(elements => elements.map(element => element.getAttribute("data-block-id")))).find(id => !before.includes(id))!;
  await builder.locator(`[data-block-id="${id}"] button[aria-pressed]`).click();
  const document = scope.getByRole("textbox", { name: label, exact: true });
  await expect(document.locator("..")).toHaveAttribute("data-text-editor-ready", "true");
  await document.focus();
  await document.press("ControlOrMeta+A");
  await page.keyboard.insertText(source);
  await expect(document).toHaveValue(source);
  return id;
}


/** 📏️ Measures retained public mesh coordinates independently of provider parameters or progress state. */
async function worldMeshHeights(scope: ReturnType<Page["locator"]>): Promise<number[]> {
  const encoded = await scope.locator("[data-meshes-json]").first().getAttribute("data-meshes-json");
  if (encoded === null) return [];
  const heights = (JSON.parse(encoded) as { data: string }[]).map(mesh => {
    const { positions } = JSON.parse(mesh.data) as { positions: number[] };
    expect(positions.length).toBeGreaterThan(0);
    expect(positions.length % 3).toBe(0);
    expect(positions.every(Number.isFinite)).toBe(true);
    const z = positions.filter((_value, index) => index % 3 === 2);
    return Math.round((Math.max(...z) - Math.min(...z)) * 100_000) / 100_000;
  });
  return [...new Set(heights)].sort((a, b) => a - b);
}

/** 🖼️ Compares the same interior pixel coordinates using the independent PNG decoder. */
function changedInteriorPixels(before:Buffer,after:Buffer):number{
 const a=PNG.sync.read(before),b=PNG.sync.read(after);expect([b.width,b.height]).toEqual([a.width,a.height]);const inset=Math.max(1,Math.floor(Math.min(a.width,a.height)/4));let changed=0;
 for(let y=inset;y<a.height-inset;y++)for(let x=inset;x<a.width-inset;x++){const index=(y*a.width+x)*4;if(a.data[index]!==b.data[index]||a.data[index+1]!==b.data[index+1]||a.data[index+2]!==b.data[index+2])changed++;}
 return changed;
}

//#region 🪪️PlayPanes
type PlayPane = { readonly variant: string; readonly label: string; readonly example?: string; readonly exampleLabel?: string };

/** 🪪️ Reads the pane catalog as data instead of importing app modules, which drag the React runtime into Node's loader. */
function playPanes(): readonly PlayPane[] {
  const catalog = JSON.parse(readFileSync(join(import.meta.dirname, "..", "..", "🔨️modules", "🧩️runtime", "🔣️.json"), "utf8")) as { readonly groups: readonly { readonly panes: readonly PlayPane[] }[] };
  return catalog.groups.flatMap(group => group.panes);
}

type SurfaceRole = "editor" | "viewer";
const roleContract = JSON.parse(readFileSync(join(import.meta.dirname, "🧫️fixtures/🔀️roles/🔣️.json"), "utf8")) as {
  readonly initialRole: SurfaceRole;
  readonly dismissControlId: string;
  readonly settlement: { readonly controlId: string; readonly busy: boolean; readonly beforePaint: boolean };
  readonly steps: readonly { readonly role: SurfaceRole; readonly controlId: string; readonly painted: boolean }[];
};
//#endregion 🪪️PlayPanes

/** ⏱️ Cold wasm plugin boots can be slow — generous so the suite reports real defects, not infrastructure latency. */
const SHELL_READY_TIMEOUT_MS = 120_000;
const TEST_TIMEOUT_MS = 240_000;

/** 🕊️ Quiet window after the network settles: the shell announces the boot example after "ready",
 * and a refused announcement is only logged once the guest answers. */
const BOOT_SETTLE_MS = 2_000;

/** 📄️ A DOM main region with neither text nor this many elements rendered nothing a reader sees. */
const MINIMUM_MAIN_REGION_ELEMENTS = 10;

/** 🖼️ The smallest edge an image asset may have and still be the CONTENT of the pixel layer it
 * fills. `raster`'s composite declares a 1024×1024 `pixel` layer whose `imageKey` resolves to the 2×2
 * `semio-emblem` placeholder, decodes nothing (`📓️raster.md`: `atob` is never called) and paints an empty
 * canvas — while "the document has a layer and the scene has an asset" reads perfectly healthy. Eight
 * pixels a side is far below any authored demo and far above a placeholder. */
const MINIMUM_IMAGE_ASSET_EDGE = 8;

/** ⏳️ A retained lane can land after the boot settle — `energy`'s 4 542-character `data-meshes-json`
 * was still empty 2.5 s after `data-shell-ready` and full at 4 s — so the witness is polled rather than
 * read once. A painted pane answers on the first read (≈20 ms); only a genuinely empty one pays the wait. */
const PAINT_WITNESS_DEADLINE_MS = 4_000;
const PAINT_WITNESS_POLL_MS = 250;

/** 🎨️ "Non-uniform" is literal: a canvas of one flat colour has exactly one distinct interior colour. */
const RELEASE_MINIMUM_CANVAS_COLORS = 2;

/** 👂️ Collects page errors, console errors and refused inputs — a refused input is the shell's
 * "The input could not be delivered" notice, logged only as a warning. */
function collectErrors(page: Page): { readonly pageErrors: string[]; readonly consoleErrors: string[]; readonly refusedInputs: string[]; readonly resourceErrors: string[]; readonly stop: () => void } {
  const pageErrors: string[] = [], consoleErrors: string[] = [], refusedInputs: string[] = [], resourceErrors: string[] = [];
  let collecting = true;
  const stop = () => { collecting = false; };
  page.on("close", stop);
  page.on("pageerror", error => { if (collecting) pageErrors.push(`${error.name}: ${error.message}`); });
  page.on("console", message => {
    if (!collecting) return;
    if (message.type() === "error") consoleErrors.push(message.text());
    else if (/^input #\d+ .* refused: /.test(message.text())) refusedInputs.push(message.text());
  });
  page.on("response", response => {
    if (collecting && response.status() >= 400) resourceErrors.push(`${response.status()} ${response.url()}`);
  });
  page.on("requestfailed", request => {
    if (collecting && !page.isClosed()) resourceErrors.push(`${request.failure()?.errorText ?? "network request failed"} ${request.method()} ${request.url()}`);
  });
  return { pageErrors, consoleErrors, refusedInputs, resourceErrors, stop };
}

//#region 🖼️VisibleContent
/** 🚀️ True only for the published-release run (`TestReleaseScript` always exports the origin map). The release
 * gate additionally requires a non-uniform canvas for every pane with a canvas, healthy window bodies and
 * the SPA-fallback check for code and data assets; the dev run keeps its established assertions. */
const RELEASE_RUN = process.env.PLAY_E2E_RELEASE_ORIGINS !== undefined;
const FALLBACK_ASSET_PATHS: readonly RegExp[] = RELEASE_RUN ? [MEDIA_ASSET_PATH, CODE_ASSET_PATH] : [MEDIA_ASSET_PATH];

/** 🏚️ Collects every asset request the server answered with a document instead of the asset. */
function collectSpaFallbackAssets(page: Page): string[] {
  const answered: string[] = [];
  page.on("response", response => {
    const finding = spaFallbackAnswer(response.url(), response.headers()["content-type"] ?? "", response.status(), FALLBACK_ASSET_PATHS);
    if (finding !== undefined) answered.push(finding);
  });
  return answered;
}

/** 🪟️ One mounted window's verdict on whether it PAINTED anything, read from what its host
 * publishes rather than from pixels. */
type WindowWitness = { readonly surface: string; readonly kind: "world3d" | "paint2d" | "dom"; readonly painted: boolean; readonly detail: string };
type PaintWitness = { readonly painted: boolean; readonly detail: string };

/** 🔬️ Asks every window of the pane, in its OWN terms, whether it painted — evaluated inside the
 * page so one round trip answers for the whole pane (≈20 ms).
 *
 * Pixels alone cannot answer this. An element screenshot is the PAGE screenshot clipped to the element box, so
 * the window chrome that overlaps a full-bleed viewport (header, gutters, overlays) lands inside the crop
 * and a blank `raster` composite censuses 118–316 distinct colours; and a `drawImage` readback of the live
 * canvas returns transparent for every WebGPU surface in this host (`raster`'s composite reports
 * `getContext("webgpu")`), painted or not. Both routes were measured on :6033 and both are false greens.
 *
 * So each window is asked what it retains:
 * — a 3D world window publishes its retained geometry on its own surface element
 *   (`data-meshes-json` / `data-instances-json`, written by `🌐️World3dHost`) — it must hold at least one
 *   mesh or instance, a draw receipt from its current mounted geometry and varying interior
 *   pixels in a physical canvas screenshot;
 * — a raster window publishes its layer forest and every texture's decoded extent on its own surface
 *   element (`data-layers-json` / `data-assets-json`, written by `🖌️Paint2dHost`) — it must hold at
 *   least one VISIBLE layer whose image asset is at least `minimumEdge` pixels a side, which is what
 *   separates a composite that draws from a layer over a 2×2 placeholder;
 * — every other window is judged by its own region's text and element count.
 *
 * The pane passes when ANY of its windows paints: `sourcing` and `energy` mount a 3D viewport next to
 * tables, and `📓️audit-visual-2.md` calls `sourcing`'s viewport correctly near-empty while the pane is
 * full of content, so a rule keyed to the largest window alone would red a healthy pane. */
const IFC_DEMO_VARIANT = ifcWorkflow.variant;

async function readPaintWitnesses(page: Page, variant: string, requiresWorldDraw: boolean): Promise<readonly WindowWitness[]> {
  return page.evaluate(({ id, minimumElements, minimumEdge, requiresWorldDraw }) => {
    const pane = document.querySelector(`[data-layered-pane="${id}"]`);
    if (!pane) return [];
    const area = (element: Element): number => { const box = element.getBoundingClientRect(); return box.width * box.height; };
    const size = (text: string | null): number => {
      if (typeof text !== "string" || text.length === 0) return 0;
      try { const value = JSON.parse(text); return Array.isArray(value) ? value.length : value && typeof value === "object" ? Object.keys(value).length : 0; } catch { return 0; }
    };
    const domWitness = (region: Element, surface: string): WindowWitness => {
      const content = region.querySelector(':scope > [data-slot="pane-host-root"]');
      if (!content || area(content) === 0) return { surface, kind: "dom", painted: false, detail: "the window mounted no visible content host" };
      const clone = content.cloneNode(true) as HTMLElement;
      clone.querySelectorAll('[data-slot="pane-host"], [role="status"][aria-busy="true"], [hidden], [aria-hidden="true"]').forEach((element) => element.remove());
      const text = (clone.textContent ?? "").trim().length;
      const elements = clone.querySelectorAll("*").length;
      return { surface, kind: "dom", painted: text > 0 || elements >= minimumElements, detail: `${text} content characters, ${elements} content elements` };
    };
    const surfaces = [...pane.querySelectorAll("[data-surface-id]")];
    if (surfaces.length === 0) {
      return [...pane.querySelectorAll('[data-slot="window-body"]')].sort((a, b) => area(b) - area(a)).map((body, index) => domWitness(body, `(window body ${index})`));
    }
    return surfaces.sort((a, b) => area(b) - area(a)).map((element): { surface: string; kind: "world3d" | "paint2d" | "dom"; painted: boolean; detail: string } => {
      const surface = element.getAttribute("data-surface-id") ?? "(unnamed)";
      const meshes = element.getAttribute("data-meshes-json"), instances = element.getAttribute("data-instances-json");
      if (meshes !== null || instances !== null) {
        const canvases = [...element.querySelectorAll<HTMLCanvasElement>("canvas")];
        const revision = element.getAttribute("data-world-geometry-revision");
        const drawn = revision !== null && canvases.some(canvas => canvas.dataset.worldGeometryRevision === revision && Number(canvas.dataset.worldGeometryVertices) > 0);
        return { surface, kind: "world3d", painted: area(element) > 0 && size(meshes) + size(instances) > 0 && (!requiresWorldDraw || drawn), detail: `${size(meshes)} meshes, ${size(instances)} instances; drawn geometry=${canvases.map(canvas => canvas.dataset.worldGeometryDrawn ?? "none").join(",")}` };
      }
      const layersJson = element.getAttribute("data-layers-json"), assetsJson = element.getAttribute("data-assets-json");
      if (layersJson !== null || assetsJson !== null || element.classList.contains("semio-paint-2d-canvas-surface")) {
        if (layersJson === null || assetsJson === null) return { surface, kind: "paint2d", painted: false, detail: "the paint surface published no data-layers-json/data-assets-json witness" };
        const assets = (() => { try { return JSON.parse(assetsJson ?? "{}") as Record<string, { width?: number | null; height?: number | null }>; } catch { return {}; } })();
        const layers = (() => { try { const value = JSON.parse(layersJson ?? "[]"); return (Array.isArray(value) ? value : []) as readonly Record<string, unknown>[]; } catch { return []; } })();
        const drawn = layers.filter((layer) => layer.visible !== false && typeof layer.imageKey === "string").map((layer) => {
          const asset = assets[layer.imageKey as string];
          return { layer: String(layer.id ?? layer.imageKey), key: String(layer.imageKey), w: asset?.width ?? null, h: asset?.height ?? null, present: asset !== undefined };
        });
        const painted = drawn.filter((row) => row.w !== null && row.h !== null && row.w >= minimumEdge && row.h >= minimumEdge);
        const shown = drawn.map((row) => `${row.layer}→${row.key} ${!row.present ? "(missing asset)" : row.w !== null && row.h !== null ? `${row.w}×${row.h}` : "(no readable extent)"}`).join(", ") || "no visible image layer";
        return { surface, kind: "paint2d", painted: painted.length > 0, detail: `${layers.length} layers, ${Object.keys(assets).length} assets: ${shown}` };
      }
      const region = element.closest('[data-slot="window-body"]') ?? element;
      return domWitness(region, surface);
    });
  }, { id: variant, minimumElements: MINIMUM_MAIN_REGION_ELEMENTS, minimumEdge: MINIMUM_IMAGE_ASSET_EDGE, requiresWorldDraw });
}

/** 🖼️ Polls {@link readPaintWitnesses} until some window paints or the deadline passes, and renders
 * the verdict of every window so a failure names the exact empty one. */
async function paintWitness(page: Page, variant: string): Promise<PaintWitness> {
  const requiresWorldDraw = variant === "generation3d" || variant === IFC_DEMO_VARIANT;
  const qualifies = (witness: WindowWitness) => witness.painted && (!requiresWorldDraw || witness.kind === "world3d");
  const deadline = Date.now() + PAINT_WITNESS_DEADLINE_MS;
  let witnesses = await readPaintWitnesses(page, variant, requiresWorldDraw);
  while (!witnesses.some(qualifies) && Date.now() < deadline) {
    await page.waitForTimeout(PAINT_WITNESS_POLL_MS);
    witnesses = await readPaintWitnesses(page, variant, requiresWorldDraw);
  }
  for (const witness of witnesses) {
    if (!requiresWorldDraw || !qualifies(witness)) continue;
    const surface = page.locator(`[data-layered-pane="${variant}"] [data-surface-id="${witness.surface}"]`).first();
    if (variant === IFC_DEMO_VARIANT) {
      const state = await surface.evaluate(element => ({
        meshes: element.getAttribute("data-meshes-json"),
        revision: element.getAttribute("data-world-geometry-revision"),
        draws: [...element.querySelectorAll("canvas")].map(canvas => ({
          revision: canvas.getAttribute("data-world-geometry-revision"),
          meshId: canvas.getAttribute("data-world-geometry-mesh"),
          vertices: Number(canvas.dataset.worldGeometryVertices),
        })),
      }));
      expect(ifcDemoMeshDrawn(state.meshes, state.revision, state.draws), "IFC 4.3 demo must draw the authored wall in its current scene revision").toBe(true);
    }
    expect(distinctInteriorColors(await surface.locator("canvas").first().screenshot()), `${variant}: actual GPU geometry draw must produce varying interior canvas pixels`).toBeGreaterThanOrEqual(generation3dWorkflow.gpu.minimumInteriorColors);
  }
  const detail = witnesses.length === 0 ? "the pane mounted no window at all" : witnesses.map((witness) => `${witness.surface} [${witness.kind}] ${witness.painted ? "paints" : "EMPTY"} — ${witness.detail}`).join("; ");
  return { painted: witnesses.some(qualifies), detail };
}

/** 🚀️ Release gate on top of {@link paintWitness}: no framework fault surface anywhere in the pane, no empty
 * DOM window body, and — when the pane mounts a canvas — a non-uniform canvas after the settle deadline. */
async function expectReleaseVisibleContent(page: Page, variant: string): Promise<void> {
  expect(await readFrameworkFaults(page, variant), `${variant} shows a framework error, fault or refusal surface`).toEqual([]);
  expect(await readEmptyDomWindows(page, variant, MINIMUM_MAIN_REGION_ELEMENTS), `${variant} has empty DOM window bodies`).toEqual([]);
  const canvas = await awaitNonUniformCanvas(page, variant, RELEASE_MINIMUM_CANVAS_COLORS, PAINT_WITNESS_DEADLINE_MS, PAINT_WITNESS_POLL_MS);
  if (canvas !== undefined) expect(canvas.painted, `${variant} canvas is uniform — distinct interior colours per canvas: ${canvas.census.map(row => `#${row.index}=${row.colors}`).join(", ")}`).toBe(true);
}
//#endregion 🖼️VisibleContent

type ShellOutcome = "ready" | "error" | "notFound";

/** 🚦️ Waits for the pane's own `[data-shell-id]` root to report an outcome. */
async function waitForPaneShellOutcome(page: Page, paneId: string): Promise<ShellOutcome> {
  await page.waitForFunction(id => {
    const el = document.querySelector(`[data-shell-id="${id}"]`) as HTMLElement | null;
    return !!el && (el.dataset.shellReady !== undefined || el.dataset.shellError !== undefined || el.dataset.shellNotFound !== undefined);
  }, paneId, { timeout: SHELL_READY_TIMEOUT_MS });
  return page.evaluate(id => {
    const el = document.querySelector(`[data-shell-id="${id}"]`) as HTMLElement;
    return el.dataset.shellReady !== undefined ? "ready" : el.dataset.shellError !== undefined ? "error" : "notFound";
  }, paneId) as Promise<ShellOutcome>;
}

/** 🎓️ Closes an app's first-use tour through its own published control before exercising its document. */
async function dismissPaneIntroduction(page: Page, pane: PlayPane): Promise<void> {
  const shell = page.locator(`[data-shell-id="${pane.variant}"]`);
  const dismiss = shell.locator(`[id="${roleContract.dismissControlId}"]`);
  if (await dismiss.count() === 0) return;
  await dismiss.click();
  await expect(shell).not.toHaveAttribute("data-introduction-active", "true");
}

/** 🧪️ Exercises the actual picker catalogue and restores the curated document after switching. */
async function exerciseCuratedExample(page: Page, pane: PlayPane): Promise<void> {
  if (pane.exampleLabel === undefined) return;
  if (pane.example === undefined) throw new Error(`${pane.variant} example label has no authored ID`);
  const picker = page.locator(`[data-layered-pane="${pane.variant}"] [id="playground.navbar.fixture"]`);
  await expect(picker).toBeVisible();
  await expect(picker).toHaveText(pane.exampleLabel);
  await picker.click();
  const listboxId = await picker.getAttribute("aria-controls");
  if (!listboxId) throw new Error(`${pane.variant} example picker has no controlled listbox`);
  const listbox = page.getByRole("listbox").and(page.locator(`[id=${JSON.stringify(listboxId)}]`));
  const options = listbox.getByRole("option");
  const byId = (id: string) => options.and(page.locator(`[data-value=${JSON.stringify(id)}]`));
  const curated = byId(pane.example);
  const closePicker = async () => {
    await page.keyboard.press("Escape");
    await expect(picker).toHaveAttribute("aria-expanded", "false");
  };
  await expect(curated).toHaveText(pane.exampleLabel);
  await expect(curated).toHaveAttribute("aria-selected", "true");
  const choices = await options.evaluateAll(rows => rows.flatMap(row => {
    const id = row.getAttribute("data-value");
    if (!id || row.getAttribute("aria-disabled") === "true") return [];
    return [{ id, label: (row.textContent ?? "").trim() }];
  }));
  if (await options.count() === 1) {
    await expect(options).toHaveText([pane.exampleLabel]);
    await closePicker();
    return;
  }
  const alternatives = choices.filter(choice => choice.id !== pane.example);
  const alternative = alternatives.find(choice => choice.id === "__none__")
    ?? alternatives.find(choice => choice.label !== pane.exampleLabel) ?? alternatives[0];
  if (!alternative) throw new Error(`${pane.variant} example picker has no enabled alternative`);
  const alternativeOption = byId(alternative.id);
  await alternativeOption.click();
  await expect(picker).toHaveText(alternative.label);
  await page.waitForTimeout(BOOT_SETTLE_MS);
  await picker.click();
  await expect(alternativeOption).toHaveAttribute("aria-selected", "true");
  await curated.click();
  await expect(picker).toHaveText(pane.exampleLabel);
  await page.waitForTimeout(BOOT_SETTLE_MS);
  await picker.click();
  await expect(curated).toHaveAttribute("aria-selected", "true");
  await closePicker();
  const witness = await paintWitness(page, pane.variant);
  expect(witness.painted, `${pane.variant} restoring its curated example paints nothing — ${witness.detail}`).toBe(true);
}

/** 🚦️ Awaits the role transaction's guest refresh before inspecting its published window bodies. */
async function waitForSurfaceSettlement(page: Page, pane: PlayPane): Promise<void> {
  const shell = page.locator(`[data-shell-id="${pane.variant}"]`);
  const group = shell.locator(`[id="${roleContract.settlement.controlId}"]`);
  await expect(group).toBeVisible();
  await expect.poll(async () => await group.getAttribute("aria-busy") === "true", { timeout: SHELL_READY_TIMEOUT_MS }).toBe(roleContract.settlement.busy);
  expect(await waitForPaneShellOutcome(page, pane.variant)).toBe("ready");
  await expect(shell).not.toHaveAttribute("data-shell-error");
  await expect(page.locator(`[data-layered-pane="${pane.variant}"] [data-layered-pane-error]`)).toHaveCount(0);
}

/** 🔀️ Reopens the same dialect on each surface and verifies the active application independently. */
async function exerciseSurfaceRoundTrip(page: Page, pane: PlayPane): Promise<void> {
  const shell = page.locator(`[data-shell-id="${pane.variant}"]`);
  const activeRole = shell.locator('[aria-pressed="true"][data-role][data-app-id]');
  await expect(activeRole).toHaveAttribute("data-role", roleContract.initialRole);
  const appId = await activeRole.getAttribute("data-app-id");
  expect(appId).toMatch(/#editor$/);
  const dialect = appId!.slice(0, appId!.lastIndexOf("#"));
  for (const step of roleContract.steps) {
    const control = shell.locator(`[id="${step.controlId}"]`);
    await expect(control).toBeVisible();
    await expect(control).toBeEnabled();
    await control.click();
    await expect(control).toHaveAttribute("aria-pressed", "true");
    await expect(activeRole).toHaveAttribute("data-role", step.role);
    await expect(activeRole).toHaveAttribute("data-app-id", `${dialect}#${step.role}`);
    await waitForSurfaceSettlement(page, pane);
    await expect(activeRole).toHaveAttribute("data-app-id", `${dialect}#${step.role}`);
    await dismissPaneIntroduction(page, pane);
    const witness = await paintWitness(page, pane.variant);
    expect(witness.painted, `${pane.variant} ${step.role} paints nothing — ${witness.detail}`).toBe(step.painted);
  }
}

/** 🌐️ Opens the actual IFC shell in the selected Play route. */
async function openNativeIfcJourney(page: Page, { variant, dialect }: { variant: string; dialect: string } = ifcWorkflow) {
  const standalone = process.env.PLAY_E2E_IFC_ROUTE;
  await page.goto(standalone ?? `./#${variant}`);
  const paneSelector = standalone ? "body" : `[data-layered-pane="${variant}"]`;
  const scope = page.locator(paneSelector);
  if (standalone) {
    expect(await awaitBeacon(page, Date.now() + SHELL_READY_TIMEOUT_MS)).toMatch(/^ready:/u);
    await dismissIntroduction(page);
  } else {
    expect(await waitForPaneShellOutcome(page, variant)).toBe("ready");
    await dismissPaneIntroduction(page, playPanes().find(item => item.variant === variant)!);
    await expect(scope.locator(`[data-app-id="${dialect}"][aria-pressed="true"]`)).toBeVisible();
  }
  return { standalone, paneSelector, scope };
}

/** 🪟️ Selects the app window without closing a panel that already shows it. */
async function showIfcWindow(scope: Locator, id: string): Promise<void> {
  const panel = scope.locator(`[data-slot="panel"][data-panel-visible="true"]:is([data-active-tab-id="${id}"],[data-active-tab-id$="::${id}"])`).last();
  if (!(await panel.isVisible())) await scope.locator(`[data-tab-id="${id}"],[data-tab-id$="::${id}"]`).last().click();
  await expect(panel).toBeVisible();
}

test.describe("semio-tech play", () => {
  test.use({locale:"en-US"});
  test("lists one overview card per app", async ({ page }) => {
    const errors = collectErrors(page);
    const fallbackAssets = collectSpaFallbackAssets(page);
    const panes = playPanes();
    await page.goto(".");
    await page.keyboard.press("Escape");
    await expect(page.locator("[data-layered-card]")).toHaveCount(panes.length);
    await expect(page.locator('[data-slot="play-app-count"]')).toHaveText(`${panes.length} apps`);
    await expect(page.locator('[data-slot="play-pane-card-open-chip"]')).toHaveCount(0);
    const chrome = page.getByRole("navigation", { name: "semio Play" });
    await expect(chrome).toHaveAttribute("data-level", "panel");
    await expect(chrome).toHaveClass(/\bui-glass\b/);
    for (const pane of panes) await expect(page.locator(`[data-layered-card="${pane.variant}"] [data-overview-card]`)).toHaveAttribute("aria-label", new RegExp(`^Open ${pane.label.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}: `));
    for (const [width, columns] of [[820, 3], [1280, 4], [1440, 6], [1920, 8]] as const) {
      await page.setViewportSize({ width, height: 900 });
      const overlay = page.locator("[data-layered-overlay][data-card-grid]");
      await expect.poll(() => overlay.evaluate(element => getComputedStyle(element).gridTemplateColumns.split(" ").length)).toBe(columns);
    }
    await page.setViewportSize({ width: 390, height: 844 });
    await expect(page.locator("[data-layered-overview]")).toHaveAttribute("data-mode", "swipe");
    errors.stop();
    expect(errors.pageErrors).toEqual([]);
    expect(errors.consoleErrors).toEqual([]);
    expect(errors.resourceErrors).toEqual([]);
    expect(fallbackAssets, "assets answered by the SPA fallback").toEqual([]);
  });

  for (const [locale, labels] of Object.entries(flowWorkflow.locales)) test.describe(`flow ${locale}`, () => {
    test.use({ locale });
    test("commits and replays a connected graph edit", async ({ page }) => {
      test.setTimeout(TEST_TIMEOUT_MS);
      const { variant, surface, insertion, connection, slider, inspection, evaluation, wires, archive, undo, redo } = flowWorkflow;
      const errors = collectErrors(page);
      const pane = playPanes().find(item => item.variant === variant)!;
      await page.goto(`./#${variant}`);
      expect(await waitForPaneShellOutcome(page, variant)).toBe("ready");
      await dismissPaneIntroduction(page, pane);
      const scope = page.locator(`[data-layered-pane="${variant}"]`);
      const graph = scope.locator(`[data-surface-id="${surface}"][data-host-snapshot-json]`);
      const thumb = graph.getByRole("slider", { name: slider.label, exact: true });
      type GraphSnapshot = {
        widgets: { id: string; kind: string; neuronKind?: string; value?: number }[];
        synapses: typeof wires;
      };
      const snapshot = async () => JSON.parse((await graph.getAttribute("data-host-snapshot-json"))!) as GraphSnapshot;
      const sliderValue = async () => (await snapshot()).widgets.find(widget => widget.id === slider.id)?.value;
      const evaluationStatus = async (id = evaluation.id) => JSON.parse((await graph.getAttribute("data-status-json")) ?? "{}")[id]?.status;
      await expect(thumb).toHaveAttribute("aria-valuenow", String(slider.initial));
      expect(await sliderValue()).toBe(slider.initial);
      expect((await snapshot()).synapses).toMatchObject(wires);
      expect((await paintWitness(page, variant)).painted).toBe(true);
      await expect.poll(() => evaluationStatus()).toBe(evaluation.status);

      const initial = await snapshot();
      const initialIds = new Set(initial.widgets.map(widget => widget.id));
      const canvas = graph.locator('[data-gesture-surface="flow"]');
      await expect(canvas).toBeVisible();
      const { width, height } = (await canvas.boundingBox())!;
      await canvas.dblclick({ position: { x: width * insertion.xFraction, y: height * insertion.yFraction } });
      const search = graph.getByRole("textbox");
      await search.fill(insertion.operator);
      await expect(graph.getByRole("option").getByText(insertion.operator, { exact: true })).toBeVisible();
      await search.press("Enter");
      const added = async () => (await snapshot()).widgets.filter(widget => !initialIds.has(widget.id));
      await expect.poll(added).toMatchObject([{ kind: "neuron", neuronKind: insertion.operator }]);
      await expect(search).toHaveCount(0);
      const [{ id: addedId }] = await added();
      const openConnection = graph.getByTestId("flow-connect-open");
      const sourceNode = scope.getByTestId("flow-connect-source-node");
      const sourcePort = scope.getByTestId("flow-connect-source-port");
      const targetNode = scope.getByTestId("flow-connect-target-node");
      const targetPort = scope.getByTestId("flow-connect-target-port");
      const submit = scope.getByTestId("flow-connect-submit");
      await expect(openConnection).toHaveAccessibleName(labels.connectPorts);
      await openConnection.press("Enter");
      await expect(sourceNode).toBeFocused();
      await expect(sourceNode).toHaveAccessibleName(labels.sourceNode);
      await expect(sourcePort).toHaveAccessibleName(labels.sourcePort);
      await expect(targetNode).toHaveAccessibleName(labels.targetNode);
      await expect(targetPort).toHaveAccessibleName(labels.targetPort);
      await expect(submit).toHaveAccessibleName(labels.connect);
      await expect(submit).toBeDisabled();
      await sourceNode.press("Escape");
      await expect(sourceNode).toBeHidden();
      await expect(openConnection).toBeFocused();
      expect((await snapshot()).synapses).toEqual(initial.synapses);

      const newWires = async () => (await snapshot()).synapses.filter(wire => wire.to === addedId);
      const expectedWires = connection.toPorts.map(toPort => ({ from: connection.from, fromPort: connection.fromPort, to: addedId, toPort }));
      for (const [index, wire] of expectedWires.entries()) {
        await openConnection.press("Enter");
        await sourceNode.selectOption(wire.from);
        await sourcePort.selectOption(wire.fromPort);
        await targetNode.selectOption(wire.to);
        await targetPort.selectOption(wire.toPort);
        await submit.press("Enter");
        await expect.poll(newWires).toEqual(expect.arrayContaining(expectedWires.slice(0, index + 1).map(item => expect.objectContaining(item))));
      }
      await expect.poll(() => evaluationStatus(addedId)).toBe(connection.status);
      await graph.press(undo);
      await expect.poll(newWires).toMatchObject([expectedWires[0]]);
      await graph.press(redo);
      await expect.poll(newWires).toEqual(expect.arrayContaining(expectedWires.map(wire => expect.objectContaining(wire))));
      await graph.press(undo);
      await expect.poll(newWires).toHaveLength(1);
      await graph.press(undo);
      await expect.poll(newWires).toHaveLength(0);
      await graph.press(undo);
      await expect.poll(async () => (await snapshot()).widgets).toEqual(initial.widgets);
      expect((await snapshot()).synapses).toEqual(initial.synapses);

      const panel = scope.locator(`[data-slot="panel"][data-active-tab-id="${inspection.tab}"][data-panel-visible="true"]`);
      if (!(await panel.isVisible())) await scope.locator(`[id="${inspection.tab}"]`).click();
      const inspectorRow = panel.getByRole("treeitem", { name: inspection.row, exact: true });
      await expect(inspectorRow).toHaveCount(0);
      const { widgets } = await snapshot();
      for (let step = 0; step < widgets.length; step++) {
        if ((await graph.getAttribute("data-diagram-focused-node")) === slider.id) break;
        await graph.press(inspection.focusKey);
      }
      await expect(graph).toHaveAttribute("data-diagram-focused-node", slider.id);
      await graph.press(inspection.selectKey);
      await expect(inspectorRow).toBeVisible();
      await graph.press(inspection.clearKey);
      await expect(inspectorRow).toHaveCount(0);

      await thumb.press(slider.key);
      await expect.poll(sliderValue).toBe(slider.edited);
      await expect(thumb).toHaveAttribute("aria-valuenow", String(slider.edited));
      await graph.press(undo);
      await expect.poll(sliderValue).toBe(slider.initial);
      await graph.press(redo);
      await expect.poll(sliderValue).toBe(slider.edited);
      await expect.poll(() => evaluationStatus()).toBe(evaluation.status);
      expect((await snapshot()).synapses).toMatchObject(wires);

      const saved = await snapshot();
      const palette = async (title: string, command: string) => {
        await page.keyboard.press("Escape");
        await graph.focus();
        await page.keyboard.press("ControlOrMeta+p");
        await page.locator("[role=dialog] [data-slot=command-input]").first().fill(title);
        await expect(page.locator(`[data-command-item-id$="${command}"]`).first()).toBeVisible();
        const active = page.locator("[role=option][aria-selected=true]").first();
        for (let step = 0; step < 12 && !(await active.getAttribute("data-command-item-id"))?.endsWith(command); step++) await page.keyboard.press("ArrowDown");
        expect((await active.getAttribute("data-command-item-id"))?.endsWith(command)).toBe(true);
        await page.keyboard.press("Enter");
      };
      const [file] = await Promise.all([page.waitForEvent("download"), palette(labels.exportDocument, archive.exportCommand)]);
      expect(file.suggestedFilename().endsWith(archive.extension)).toBe(true);
      const buffer = readFileSync(await file.path());
      expect(buffer.length).toBeGreaterThan(0);
      await graph.press(undo);
      await expect.poll(sliderValue).toBe(slider.initial);
      const name = `flow${archive.extension}`;
      const [chooser] = await Promise.all([page.waitForEvent("filechooser"), palette(labels.importDocument, archive.importCommand)]);
      await chooser.setFiles({ name, mimeType: "application/octet-stream", buffer });
      await expect(page.getByText(labels.opened.replace("{file}", name), { exact: true })).toBeVisible({ timeout: 60_000 });
      await expect.poll(sliderValue).toBe(slider.edited);
      expect((await snapshot()).synapses).toEqual(saved.synapses);
      await expect.poll(() => evaluationStatus()).toBe(evaluation.status);
      expect(await readFrameworkFaults(page, variant)).toEqual([]);
      errors.stop();
      expect(errors.pageErrors).toEqual([]);
      expect(errors.consoleErrors).toEqual([]);
      expect(errors.resourceErrors).toEqual([]);
      expect(errors.refusedInputs).toEqual([]);
    });
  });

  test("edits a native IFC wall and reopens its exported STEP file", async ({ page }) => {
    test.setTimeout(TEST_TIMEOUT_MS);
    const { sample, wall } = ifcWorkflow;
    const proofOfConcept = process.env.PLAY_E2E_IFC_POC === "1";
    const errors = collectErrors(page);
    const fallbackAssets = collectSpaFallbackAssets(page);
    const { standalone, paneSelector, scope } = await openNativeIfcJourney(page);
    const { action, open, exported, create, historyCursor, currentDocumentId } = nativeIfcTransfers(page, paneSelector);
    const elapsed = (start: number) => Math.round(performance.now() - start);
    const timings: Record<string, number> = {};
    const field = scope.locator(detailsControlSelector(wall.field, "text")).last();
    const value = async (name: string) => {
      if (!(await field.isVisible())) await showIfcWindow(scope, "s.stdio.window.snapshot-details");
      await expect(field).toBeVisible({ timeout: SHELL_READY_TIMEOUT_MS });
      await expect(field).toHaveValue(name);
    };

    const openStarted = performance.now();
    await open("round-trip.ifc", readFileSync(new URL(`../../../../${sample}`, import.meta.url)));
    await value(wall.originalName);
    timings.openToEditableFieldMs = elapsed(openStarted);
    const baseline = await exported(!proofOfConcept);
    const baselineCursor = await historyCursor();
    expect(baselineCursor).toEqual(expect.any(Number));
    const editStarted = performance.now();
    await field.fill(wall.editedName);
    await field.press("Enter");
    await field.blur();
    await expect.poll(historyCursor).toBeGreaterThan(baselineCursor);
    const editedCursor = await historyCursor();
    await value(wall.editedName);
    timings.editToHistoryAndFieldMs = elapsed(editStarted);
    const edited = await exported();
    const baselineSource = baseline.toString("utf8");
    const originalRecord = baselineSource.split(/\r?\n/u).find(line => line.trimStart().startsWith(wall.record));
    expect(originalRecord).toContain(`'${wall.originalName}'`);
    const expectedRecord = originalRecord!.replace(`'${wall.originalName}'`, `'${wall.editedName}'`);
    expect(edited.toString("utf8")).toBe(baselineSource.replace(originalRecord!, expectedRecord));
    if (!proofOfConcept) {
      await action("undo");
      await expect.poll(historyCursor).toBe(baselineCursor);
      await value(wall.originalName);
      expect(await exported()).toEqual(baseline);
      await action("redo");
      await expect.poll(historyCursor).toBe(editedCursor);
      await value(wall.editedName);
      expect(await exported()).toEqual(edited);
    }

    const reopenStarted = performance.now();
    await open("round-trip-edited.ifc", edited);
    await value(wall.editedName);
    const canvas = scope.locator('canvas[data-world-geometry-drawn]').last();
    await expect(canvas).toBeVisible();
    const geometry = await canvas.evaluate(node => ({ vertices: Number(node.dataset.worldGeometryVertices), revision: node.dataset.worldGeometryRevision }));
    expect(geometry.vertices).toBeGreaterThan(0);
    expect(geometry.revision).toBeTruthy();
    timings.reopenToGeometryMs = elapsed(reopenStarted);
    expect(distinctInteriorColors(await canvas.screenshot())).toBeGreaterThan(1);
    expect(await exported()).toEqual(edited);
    if (!proofOfConcept) await test.step("zooms, picks the wall and follows its IFC shape reference", async () => {
      await canvas.hover();
      const beforeZoom = await canvas.screenshot();
      const zoomStarted = performance.now();
      await page.mouse.wheel(0, -400);
      await expect.poll(async () => changedInteriorPixels(beforeZoom, await canvas.screenshot()), { timeout: 10_000 }).toBeGreaterThan(32);
      timings.wheelToChangedPreviewMs = elapsed(zoomStarted);
      await showIfcWindow(scope, "s.stdio.ifc4.inspector");
      const pickStarted = performance.now();
      await canvas.click();
      const inspector = scope.locator('[data-ui-node-key="ifc-semantic-inspector"]').last();
      const heading = (name: string, id: number) => inspector.getByRole("treeitem", { name: `${name} #${id}`, exact: true });
      await expect(heading("IFCWALL", wall.entityId)).toBeVisible();
      timings.pickToInspectorMs = elapsed(pickStarted);
      await inspector.locator(`[data-ui-node-key="ifc-forward-${wall.shapeId}"]`).click();
      await expect(heading("IFCPRODUCTDEFINITIONSHAPE", wall.shapeId)).toBeVisible();
      await inspector.locator(`[data-ui-node-key="ifc-back-${wall.entityId}"]`).click();
      await expect(heading("IFCWALL", wall.entityId)).toBeVisible();
      const selected = heading("IFCWALL", wall.entityId);
      if (await selected.getAttribute("aria-expanded") === "false") await selected.locator("button[aria-expanded]").first().click();
      const nameRow = inspector.locator(`[role="treeitem"][data-ui-node-key="${detailsRowId(wall.selectedNameField)}"]`);
      await expect(nameRow).toHaveCount(1);
      await expect(nameRow).toBeVisible();
      await expect(nameRow.locator(`[data-ui-node-key="${detailsRowId(wall.selectedNameField)}-read-only"]`)).toHaveText(wall.editedName);
      await expect(nameRow.getByRole("textbox")).toHaveCount(0);
      expect(await exported()).toEqual(edited);
    });
    if (!proofOfConcept) await test.step("edits the selected IFC wall Name through its native staged action", async () => {
      const fixture = selectedNameWorkflow;
      await open("selected-wall.ifc", readFileSync(new URL(`../../../../${fixture.sample}`, import.meta.url)));
      await value(fixture.originalName);
      const inspector = scope.locator('[data-ui-node-key="ifc-semantic-inspector"]').last();
      const heading = inspector.getByRole("treeitem", { name: `IFCWALL #${fixture.entityId}`, exact: true });
      const rowId = detailsRowId(wall.selectedNameField);
      const selectedName = inspector.locator(`[data-ui-node-key="${rowId}-read-only"]`);
      const inspect = async (expected: string, pick: boolean = false) => {
        await showIfcWindow(scope, "s.stdio.ifc4.inspector");
        if (pick || !(await heading.isVisible())) {
          await expect(canvas).toBeVisible();
          await canvas.click();
        }
        await expect(heading).toBeVisible();
        if (await heading.getAttribute("aria-expanded") === "false") await heading.locator("button[aria-expanded]").first().click();
        await expect(selectedName).toHaveText(expected);
      };
      await inspect(fixture.originalName, true);
      const source = await exported();
      const sourceCursor = await historyCursor();
      const sourceDocumentId = await currentDocumentId();
      expect(sourceDocumentId).toBeTruthy();
      const opener = inspector.getByRole("button", { name: /^(Edit selected Name|Name der Auswahl bearbeiten)$/u });
      const dialog = page.getByRole("dialog", { name: /^(Complete Action|Aktion Vervollständigen)$/u });
      const name = dialog.getByRole("textbox", { name: "Name", exact: true });
      const execute = dialog.getByRole("button", { name: /^(Execute|Ausführen)$/u });
      const stage = async () => {
        await expect(opener).toHaveAttribute("data-ui-node-key", "ifc-edit-selected-name");
        await opener.focus();
        await expect(opener).toBeFocused();
        await opener.press("Enter");
        await expect(name).toHaveValue(fixture.originalName);
        await expect(execute).toBeDisabled();
        await name.fill(fixture.editedName);
        await expect(execute).toBeEnabled();
        expect(await currentDocumentId()).toBe(sourceDocumentId);
        expect(await historyCursor()).toBe(sourceCursor);
      };
      await stage();
      await dialog.getByRole("button", { name: /^(Cancel|Abbrechen)$/u }).click();
      await expect(dialog).toBeHidden();
      await inspect(fixture.originalName);
      expect(await historyCursor()).toBe(sourceCursor);
      expect(await exported()).toEqual(source);

      const editStarted = performance.now();
      await stage();
      await execute.focus();
      await expect(execute).toBeFocused();
      await execute.press("Enter");
      await expect(dialog).toBeHidden();
      await expect.poll(historyCursor).toBeGreaterThan(sourceCursor);
      expect(await currentDocumentId()).toBe(sourceDocumentId);
      const savedCursor = await historyCursor();
      await inspect(fixture.editedName);
      timings.selectedNameToHistoryAndInspectorMs = elapsed(editStarted);
      const saved = await exported();
      expect(selectedNameStepEditV1(source, saved, fixture)).toBe(true);
      await action("undo");
      await expect.poll(historyCursor).toBe(sourceCursor);
      await inspect(fixture.originalName);
      expect(await exported()).toEqual(source);
      await action("redo");
      await expect.poll(historyCursor).toBe(savedCursor);
      await inspect(fixture.editedName);
      expect(await exported()).toEqual(saved);
      await open("selected-wall-edited.ifc", saved);
      expect(await currentDocumentId()).not.toBe(sourceDocumentId);
      await value(fixture.editedName);
      await inspect(fixture.editedName, true);
      expect(await exported()).toEqual(saved);
      const selectedExport = process.env.PLAY_E2E_IFC_SELECTED_EXPORT;
      if (selectedExport) writeFileSync(selectedExport, saved);
    });
    if (standalone && !proofOfConcept) await test.step("creates and reopens a blank native IFC document", async () => {
      await create();
      const blank = await exported();
      expect(blank.toString("utf8")).toMatch(/FILE_SCHEMA\s*\(\s*\(\s*'IFC4X3_ADD2'\s*\)\s*\)/u);
      expect(blank.toString("utf8")).toMatch(/\bDATA;\s*ENDSEC;/u);
      await open("round-trip-blank.ifc", blank);
      expect(await exported()).toEqual(blank);
    });
    errors.stop();
    expect(errors.pageErrors).toEqual([]);
    expect(errors.consoleErrors).toEqual([]);
    expect(errors.refusedInputs).toEqual([]);
    expect(errors.resourceErrors).toEqual([]);
    expect(fallbackAssets).toEqual([]);
    const timingFile = process.env.PLAY_E2E_IFC_TIMINGS;
    if (timingFile) writeFileSync(timingFile, JSON.stringify(timings, null, 2));
    const exportFile = process.env.PLAY_E2E_IFC_EXPORT;
    if (exportFile) writeFileSync(exportFile, edited);
  });


  test.describe("German locale", () => {
    test.use({ locale: "de-DE" });
    test("opens the native IFC wall Name editor in German", async ({ page }) => {
      test.setTimeout(TEST_TIMEOUT_MS);
      const errors = collectErrors(page);
      const fallbackAssets = collectSpaFallbackAssets(page);
      const { paneSelector, scope } = await openNativeIfcJourney(page);
      await expect(page.locator("html")).toHaveAttribute("lang", "de");
      const { action, open, exported, historyCursor } = nativeIfcTransfers(page, paneSelector);
      const fixture = selectedNameWorkflow;
      await open("selected-wall-de.ifc", readFileSync(new URL(`../../../../${fixture.sample}`, import.meta.url)));
      const canvas = scope.locator('canvas[data-world-geometry-drawn]').last();
      await expect(canvas).toBeVisible();
      const baseline = await exported();
      const cursor = await historyCursor();
      expect(cursor).toEqual(expect.any(Number));
      await showIfcWindow(scope, "s.stdio.ifc4.inspector");
      await canvas.click();
      const inspector = scope.locator('[data-ui-node-key="ifc-semantic-inspector"]').last();
      await expect(inspector.getByRole("treeitem", { name: `IFCWALL #${fixture.entityId}`, exact: true })).toBeVisible();
      const opener = inspector.getByRole("button", { name: "Name der Auswahl bearbeiten", exact: true });
      await expect(opener).toHaveAttribute("data-ui-node-key", "ifc-edit-selected-name");
      await opener.click();
      const dialog = page.getByRole("dialog", { name: "Aktion Vervollständigen", exact: true });
      const name = dialog.getByRole("textbox", { name: "Name", exact: true });
      const execute = dialog.getByRole("button", { name: "Ausführen", exact: true });
      await expect(name).toHaveValue(fixture.originalName);
      await expect(execute).toBeDisabled();
      await name.fill("Geänderte Wand");
      await expect(execute).toBeEnabled();
      expect(await historyCursor()).toBe(cursor);
      await dialog.getByRole("button", { name: "Name entfernen", exact: true }).click();
      await expect(name).toHaveValue("");
      await expect(dialog.getByRole("button", { name: "Name setzen", exact: true })).toBeVisible();
      await expect(execute).toBeEnabled();
      expect(await historyCursor()).toBe(cursor);
      await dialog.getByRole("button", { name: "Abbrechen", exact: true }).click();
      await expect(dialog).toBeHidden();
      expect(await historyCursor()).toBe(cursor);
      expect(await exported()).toEqual(baseline);
      const germanName = fixture.germanEditedName;
      await opener.press("Enter");
      await expect(name).toHaveValue(fixture.originalName);
      await name.fill(germanName);
      await execute.press("Enter");
      await expect(dialog).toBeHidden();
      await expect.poll(historyCursor).toBeGreaterThan(cursor);
      const saved = await exported(true);
      const germanStep = { ...fixture, editedName: germanName, after: fixture.before.replace(fixture.originalName, germanName) };
      expect(selectedNameStepEditV1(baseline, saved, germanStep)).toBe(true);
      const exportProof = process.env.PLAY_E2E_IFC_GERMAN_EXPORT;
      if (exportProof) writeFileSync(exportProof, saved);
      await action("undo");
      await expect.poll(historyCursor).toBe(cursor);
      expect(await exported()).toEqual(baseline);
      errors.stop();
      expect(errors.pageErrors).toEqual([]);
      expect(errors.consoleErrors).toEqual([]);
      expect(errors.refusedInputs).toEqual([]);
      expect(errors.resourceErrors).toEqual([]);
      expect(fallbackAssets).toEqual([]);
    });
  });

  test("draws and selects native IFC geometry from the official I-profile column", async ({ page }) => {
    const route = process.env.PLAY_E2E_IFC_ROUTE;
    test.skip(!route || process.env.PLAY_E2E_IFC_POC === "1", "Runs against the standalone native IFC editor");
    test.setTimeout(TEST_TIMEOUT_MS);
    const errors = collectErrors(page);
    const fallbackAssets = collectSpaFallbackAssets(page);
    await page.goto(route!);
    expect(await awaitBeacon(page, Date.now() + SHELL_READY_TIMEOUT_MS)).toMatch(/^ready:/u);
    await dismissIntroduction(page);
    const { action, open, exported, historyCursor, currentDocumentId } = nativeIfcTransfers(page, "body");
    const fixture = readFileSync(new URL(`../../../../${officialColumnName.sample}`, import.meta.url));
    await open("official-i-profile.ifc", fixture);
    const view = page.locator("body");
    const canvas = view.locator("canvas[data-world-geometry-drawn]").last();
    await expect(canvas).toBeVisible({ timeout: SHELL_READY_TIMEOUT_MS });
    await expect.poll(async () => Number(await canvas.getAttribute("data-world-geometry-vertices"))).toBeGreaterThan(0);
    expect(distinctInteriorColors(await canvas.screenshot())).toBeGreaterThan(1);
    const imported = await exported();
    expect(imported.toString("utf8")).toMatch(/FILE_SCHEMA\s*\(\s*\(\s*'IFC4X3_ADD2'\s*\)\s*\)/u);
    expect(imported.toString("utf8")).toMatch(/#210\s*=\s*IFCCOLUMN\s*\(/u);
    await showIfcWindow(view, "s.stdio.ifc4.inspector");
    await canvas.click();
    const inspector = view.locator('[data-ui-node-key="ifc-semantic-inspector"]').last();
    await expect(inspector.getByRole("treeitem", { name: "IFCCOLUMN #210", exact: true })).toBeVisible();
    expect(await exported()).toEqual(imported);
    await test.step("assigns and undoes an unset Name on the selected IFC column", async () => {
      const fixture = officialColumnName;
      const unnamed = replaceOfficialColumnNameV1(imported, fixture, fixture.originalName, null);
      expect(unnamed).toBeDefined();
      await open("official-i-profile-unnamed.ifc", unnamed!);
      await showIfcWindow(view, "s.stdio.ifc4.inspector");
      await canvas.click();
      await expect(inspector.getByRole("treeitem", { name: `IFCCOLUMN #${fixture.entityId}`, exact: true })).toBeVisible();
      const baseline = await exported();
      const cursor = await historyCursor();
      const sourceDocumentId = await currentDocumentId();
      expect(sourceDocumentId).toBeTruthy();
      expect(cursor).toEqual(expect.any(Number));
      const expected = replaceOfficialColumnNameV1(baseline, fixture, null, fixture.assignedName);
      expect(expected).toBeDefined();

      const opener = inspector.getByRole("button", { name: "Edit selected Name", exact: true });
      await expect(opener).toHaveAttribute("data-ui-node-key", "ifc-edit-selected-name");
      await opener.click();
      const dialog = page.getByRole("dialog", { name: "Complete Action", exact: true });
      const name = dialog.getByRole("textbox", { name: "Name", exact: true });
      const execute = dialog.getByRole("button", { name: "Execute", exact: true });
      await expect(name).toHaveValue("");
      await expect(execute).toBeDisabled();
      await name.fill(fixture.assignedName);
      await expect(execute).toBeEnabled();
      expect(await historyCursor()).toBe(cursor);
      await execute.click();
      await expect(dialog).toBeHidden();
      await expect.poll(historyCursor).toBeGreaterThan(cursor);
      expect(await currentDocumentId()).toBe(sourceDocumentId);
      const assignedCursor = await historyCursor();
      const saved = await exported();
      expect(saved).toEqual(expected);
      await action("undo");
      await expect.poll(historyCursor).toBe(cursor);
      expect(await exported()).toEqual(baseline);
      await action("redo");
      await expect.poll(historyCursor).toBe(assignedCursor);
      expect(await exported()).toEqual(saved);
      await open("official-i-profile-assigned.ifc", saved);
      expect(await currentDocumentId()).not.toBe(sourceDocumentId);
      await showIfcWindow(view, "s.stdio.ifc4.inspector");
      await canvas.click();
      await expect(inspector.getByRole("treeitem", { name: `IFCCOLUMN #${fixture.entityId}`, exact: true })).toBeVisible();
      await opener.click();
      await expect(name).toHaveValue(fixture.assignedName);
      await expect(execute).toBeDisabled();
      const reopenedCursor = await historyCursor();
      await dialog.getByRole("button", { name: "Unset Name", exact: true }).click();
      await expect(name).toHaveValue("");
      await expect(execute).toBeEnabled();
      expect(await historyCursor()).toBe(reopenedCursor);
      await execute.click();
      await expect(dialog).toBeHidden();
      await expect.poll(historyCursor).toBeGreaterThan(reopenedCursor);
      const clearedCursor = await historyCursor();
      const cleared = await exported();
      expect(cleared).toEqual(replaceOfficialColumnNameV1(saved, fixture, fixture.assignedName, null));

      await showIfcWindow(view, "s.stdio.ifc4.inspector");
      await expect(inspector.getByRole("treeitem", { name: `IFCCOLUMN #${fixture.entityId}`, exact: true })).toBeVisible();
      await opener.click();
      await expect(name).toHaveValue("");
      await expect(execute).toBeDisabled();
      await dialog.getByRole("button", { name: "Set Name", exact: true }).click();
      await expect(name).toHaveValue("");
      await expect(execute).toBeEnabled();
      expect(await historyCursor()).toBe(clearedCursor);
      await execute.click();
      await expect(dialog).toBeHidden();
      await expect.poll(historyCursor).toBeGreaterThan(clearedCursor);
      const empty = await exported();
      expect(empty).toEqual(replaceOfficialColumnNameV1(cleared, fixture, null, ""));
      await action("undo");
      await expect.poll(historyCursor).toBe(clearedCursor);
      expect(await exported()).toEqual(cleared);
      await action("undo");
      await expect.poll(historyCursor).toBe(reopenedCursor);
      expect(await exported()).toEqual(saved);
      const outputs = [
        [process.env.PLAY_E2E_IFC_COLUMN_EXPORT, saved],
        [process.env.PLAY_E2E_IFC_COLUMN_UNSET_EXPORT, cleared],
        [process.env.PLAY_E2E_IFC_COLUMN_EMPTY_EXPORT, empty],
      ] as const;
      for (const [path, bytes] of outputs) if (path) writeFileSync(path, bytes);
    });

    errors.stop();
    expect(errors.pageErrors).toEqual([]);
    expect(errors.consoleErrors).toEqual([]);
    expect(errors.refusedInputs).toEqual([]);
    expect(errors.resourceErrors).toEqual([]);
    expect(fallbackAssets).toEqual([]);
  });

  test("opens the declared IFC edition from another active IFC editor", async ({ page }) => {
    test.skip(process.env.PLAY_E2E_IFC_POC === "1", "Requires the mounted s IFC catalog");
    test.setTimeout(TEST_TIMEOUT_MS);
    const edition = ifcWorkflow.otherEditions.find(entry => entry.schema === "IFC4")!;
    const errors = collectErrors(page);
    const fallbackAssets = collectSpaFallbackAssets(page);
    const { paneSelector, scope } = await openNativeIfcJourney(page);
    const { open, exported } = nativeIfcTransfers(page, paneSelector);
    const source = readFileSync(new URL(`../../../../${edition.sample}`, import.meta.url), "utf8");
    const decoy = "/* FILE_SCHEMA(('IFC2X3')); " + "x".repeat(5300) + " */";
    const picked = source.replace(/HEADER\s*;/u, (header) => header + "\n" + decoy);
    expect(picked).not.toBe(source);
    await open("edition-from-header.ifc", Buffer.from(picked));
    const app = `[data-app-id="${edition.dialect}"][data-role="editor"]`;
    await expect(scope.locator(`${app}[aria-pressed="true"], ${app}[data-slot="surface-role-chip"]`).first()).toBeVisible();
    const saved = await exported(true);
    expect(saved.toString("utf8")).toMatch(/FILE_SCHEMA\s*\(\s*\(\s*'IFC4'\s*\)\s*\)/u);
    expect(saved.toString("utf8")).toMatch(new RegExp(`#${edition.productId}\\s*=\\s*IFCCOLUMN\\s*\\(`, "u"));
    errors.stop();
    expect(errors.pageErrors).toEqual([]);
    expect(errors.consoleErrors).toEqual([]);
    expect(errors.refusedInputs).toEqual([]);
    expect(errors.resourceErrors).toEqual([]);
    expect(fallbackAssets).toEqual([]);
  });


  test("opens and saves IFCZIP through the mounted IFC file commands", async ({ page }) => {
    test.skip(process.env.PLAY_E2E_IFC_POC === "1", "Requires the mounted s IFC catalog");
    test.setTimeout(TEST_TIMEOUT_MS);
    const errors = collectErrors(page);
    const fallbackAssets = collectSpaFallbackAssets(page);
    const { paneSelector, scope } = await openNativeIfcJourney(page);
    const { open, exported } = nativeIfcTransfers(page, paneSelector);
    const source = readFileSync(new URL(`../../../../${ifcWorkflow.sample}`, import.meta.url));
    await open("Archive journey.ifczip", Buffer.from(zipSync({ "Archive journey.ifc": source })));
    const raw = await exported(true);
    const [download] = await Promise.all([
      page.waitForEvent("download"),
      clickCommandRow(page, "saveArtifactFile.alternative.ifczip").then(command => expect(command).not.toBe("absent")),
    ]);
    expect(download.suggestedFilename()).toMatch(/\.ifczip$/iu);
    const pages: Buffer[] = [];
    for await (const chunk of await download.createReadStream()) pages.push(chunk);
    const archive = Buffer.concat(pages);
    const entries = unzipSync(archive);
    expect(Object.keys(entries)).toEqual(["Archive journey.ifc"]);
    expect(Buffer.from(entries["Archive journey.ifc"]!)).toEqual(raw);
    await open("Reopen IFCZIP.ifczip", archive);
    await expect(scope.locator("[data-notice-code='shell.documentTransfer.file-opened']").last()).toBeVisible();
    expect(await exported(true)).toEqual(raw);
    const archiveProof = process.env.PLAY_E2E_IFC_ZIP_EXPORT;
    const rawProof = process.env.PLAY_E2E_IFC_ZIP_RAW_EXPORT;
    if (archiveProof) writeFileSync(archiveProof, archive);
    if (rawProof) writeFileSync(rawProof, raw);
    errors.stop();
    expect(errors.pageErrors).toEqual([]);
    expect(errors.consoleErrors).toEqual([]);
    expect(errors.refusedInputs).toEqual([]);
    expect(errors.resourceErrors).toEqual([]);
    expect(fallbackAssets).toEqual([]);
  });


  test("reopens the same kept IFC artifact and traverses its new edit history", async ({ page }) => {
    test.skip(!process.env.PLAY_E2E_IFC_ROUTE || process.env.PLAY_E2E_IFC_POC === "1", "Requires the standalone native s document library");
    test.setTimeout(TEST_TIMEOUT_MS);
    const errors = collectErrors(page);
    const fallbackAssets = collectSpaFallbackAssets(page);
    const { paneSelector, scope } = await openNativeIfcJourney(page);
    const { action, open, exported, historyCursor, currentDocumentId } = nativeIfcTransfers(page, paneSelector);
    const fixture = selectedNameWorkflow;
    const source = readFileSync(new URL(`../../../../${fixture.sample}`, import.meta.url));
    const first = "Kept IFC wall";
    const second = "Separate IFC wall";
    await open(first + ".ifc", source);
    const firstId = await currentDocumentId();
    expect(firstId).toBeTruthy();
    const baseline = await exported(true);
    await open(second + ".ifc", source);
    const secondId = await currentDocumentId();
    expect(secondId).toBeTruthy();
    expect(secondId).not.toBe(firstId);
    const secondBaseline = await exported(true);
    const reopen = async (label: string, documentId: string | null) => {
      expect(await clickCommandRow(page, "documents.show")).not.toBe("absent");
      await page.getByRole("button", { name: `Open “${label}”`, exact: true }).click();
      await expect.poll(currentDocumentId, { timeout: SHELL_READY_TIMEOUT_MS }).toBe(documentId);
    };
    await page.reload();
    expect(await awaitBeacon(page, Date.now() + SHELL_READY_TIMEOUT_MS)).toMatch(/^ready:/u);
    await dismissIntroduction(page);
    await reopen(first, firstId);
    expect(await exported(true)).toEqual(baseline);

    await showIfcWindow(scope, "s.stdio.ifc4.inspector");
    const canvas = scope.locator("canvas[data-world-geometry-drawn]").last();
    await expect(canvas).toBeVisible();
    await canvas.click();
    const inspector = scope.locator('[data-ui-node-key="ifc-semantic-inspector"]').last();
    await expect(inspector.getByRole("treeitem", { name: `IFCWALL #${fixture.entityId}`, exact: true })).toBeVisible();
    const cursor = await historyCursor();
    expect(cursor).toEqual(expect.any(Number));
    await inspector.getByRole("button", { name: "Edit selected Name", exact: true }).press("Enter");
    const dialog = page.getByRole("dialog", { name: "Complete Action", exact: true });
    const name = dialog.getByRole("textbox", { name: "Name", exact: true });
    await expect(name).toHaveValue(fixture.originalName);
    await name.fill(fixture.editedName);
    await dialog.getByRole("button", { name: "Execute", exact: true }).press("Enter");
    await expect(dialog).toBeHidden();
    await expect.poll(historyCursor).toBeGreaterThan(cursor);
    const editedCursor = await historyCursor();
    const edited = await exported(true);
    expect(selectedNameStepEditV1(baseline, edited, fixture)).toBe(true);
    await action("undo");
    await expect.poll(historyCursor).toBe(cursor);
    expect(await exported(true)).toEqual(baseline);
    await action("redo");
    await expect.poll(historyCursor).toBe(editedCursor);
    expect(await exported(true)).toEqual(edited);
    expect(await currentDocumentId()).toBe(firstId);
    await reopen(second, secondId);
    expect(await exported(true)).toEqual(secondBaseline);
    const keptProof = process.env.PLAY_E2E_IFC_KEPT_EXPORT;
    if (keptProof) writeFileSync(keptProof, edited);
    errors.stop();
    expect(errors.pageErrors).toEqual([]);
    expect(errors.consoleErrors).toEqual([]);
    expect(errors.refusedInputs).toEqual([]);
    expect(errors.resourceErrors).toEqual([]);
    expect(fallbackAssets).toEqual([]);
  });

  for (const edition of ifcWorkflow.otherEditions) test(`round-trips the native IFC edition ${edition.schema} and creates a new document`, async ({ page }) => {
    test.setTimeout(TEST_TIMEOUT_MS);
    const errors = collectErrors(page);
    const fallbackAssets = collectSpaFallbackAssets(page);
    const { paneSelector, scope } = await openNativeIfcJourney(page, edition);
    const { action, open, exported, create, historyCursor, currentDocumentId } = nativeIfcTransfers(page, paneSelector);
    const app = `[data-app-id="${edition.dialect}"][data-role="editor"]`;
    const editor = scope.locator(`${app}[aria-pressed="true"], ${app}[data-slot="surface-role-chip"]`).first();
    const fileSchema = new RegExp(`FILE_SCHEMA\\s*\\(\\s*\\(\\s*'${edition.schema}'\\s*\\)\\s*\\)`, "u");
    await open(`sample-${edition.schema}.ifc`, readFileSync(new URL(`../../../../${edition.sample}`, import.meta.url)));
    await expect(editor).toBeVisible();
    const importedDocument = await currentDocumentId();
    expect(importedDocument).toEqual(expect.any(String));
    const saved = await exported();
    const source = saved.toString("utf8");
    expect(source).toMatch(fileSchema);
    const header = /\bFILE_NAME\s*\(\s*'/u.exec(source);
    expect(header).not.toBeNull();
    const nameStart = header!.index + header![0].length;
    const nameEnd = nameStart + edition.originalName.length;
    expect(source.slice(nameStart, nameEnd + 1)).toBe(`${edition.originalName}'`);

    await showIfcWindow(scope, "s.stdio.window.snapshot-details");
    const segments = edition.nameField.split("/").slice(1);
    for (let depth = 1; depth < segments.length; depth++) {
      const pointer = `/${segments.slice(0, depth).join("/")}`;
      const row = scope.locator(`[role="treeitem"][data-ui-node-key="${detailsRowId(pointer)}"]`).last();
      await expect(row).toBeVisible();
      if (await row.getAttribute("aria-expanded") === "false") {
        await row.locator("button[aria-expanded]").first().click();
        await expect(row).toHaveAttribute("aria-expanded", "true");
      }
    }
    const field = scope.locator(detailsControlSelector(edition.nameField, "text")).last();
    await expect(field).toHaveValue(edition.originalName);
    const baselineCursor = await historyCursor();
    expect(baselineCursor).toEqual(expect.any(Number));
    await field.fill(edition.editedName);
    await field.press("Enter");
    await field.blur();
    await expect.poll(historyCursor).toBeGreaterThan(baselineCursor);
    const editedCursor = await historyCursor();
    expect(await currentDocumentId()).toBe(importedDocument);
    await expect(field).toHaveValue(edition.editedName);
    let edited = await exported();
    expect(edited.toString("utf8")).toBe(source.slice(0, nameStart) + edition.editedName + source.slice(nameEnd));
    await action("undo");
    await expect.poll(historyCursor).toBe(baselineCursor);
    await expect(field).toHaveValue(edition.originalName);
    expect(await exported()).toEqual(saved);
    await action("redo");
    await expect.poll(historyCursor).toBe(editedCursor);
    await expect(field).toHaveValue(edition.editedName);
    expect(await exported()).toEqual(edited);

    const selectProductName = async () => {
      await showIfcWindow(scope, edition.inspectorBody);
      const canvas = scope.locator("canvas[data-world-geometry-drawn]").last();
      await expect(canvas).toBeVisible();
      await expect.poll(() => canvas.evaluate((element, product) => {
        const owner = element.closest("[data-meshes-json]");
        const revision = element.getAttribute("data-world-geometry-revision");
        const drawn: string[] = JSON.parse(element.getAttribute("data-world-geometry-drawn-ids") ?? "[]");
        return !!revision && revision === owner?.getAttribute("data-world-geometry-revision") &&
          Number(element.getAttribute("data-world-geometry-vertices")) > 0 && drawn.includes(product);
      }, `ifc-${edition.productId}`)).toBe(true);
      const inspector = scope.locator(`[data-ui-node-key="${edition.inspectorNode}"]`).last();
      const selectedRow = inspector.locator(`[role="treeitem"][data-ui-node-key="${detailsRowId(`/ifc-${edition.productId}`)}"]`).last();
      await canvas.click();
      await expect(inspector).toBeVisible();
      await expect(selectedRow).toBeVisible();
      const segments = edition.entityNameField.split("/").slice(1);
      for (let depth = 1; depth < segments.length; depth++) {
        const pointer = `/${segments.slice(0, depth).join("/")}`;
        const row = inspector.locator(`[role="treeitem"][data-ui-node-key="${detailsRowId(pointer)}"]`).last();
        await expect(row).toBeVisible();
        if (await row.getAttribute("aria-expanded") === "false") {
          await row.locator("button[aria-expanded]").first().click();
          await expect(row).toHaveAttribute("aria-expanded", "true");
        }
      }
      const field = inspector.locator(detailsControlSelector(edition.entityNameField, "text")).last();
      await expect(field).toBeVisible();
      return field;
    };
    const productField = await selectProductName();
    await expect(productField).toHaveValue(edition.entityOriginalName);
    const productBaseline = edited;
    const productBaselineCursor = await historyCursor();
    await productField.fill(edition.entityEditedName);
    await productField.press("Enter");
    await productField.blur();
    await expect.poll(historyCursor).toBeGreaterThan(productBaselineCursor);
    const productEditedCursor = await historyCursor();
    expect(await currentDocumentId()).toBe(importedDocument);
    await expect(productField).toHaveValue(edition.entityEditedName);
    edited = await exported();
    const productSource = productBaseline.toString("utf8");
    const productRecord = productSource.split(/\r?\n/u).find(line => new RegExp(`^\\s*#${edition.productId}\\s*=`, "u").test(line));
    expect(productRecord).toContain(`'${edition.entityOriginalName}'`);
    const updatedRecord = productRecord!.replace(`'${edition.entityOriginalName}'`, `'${edition.entityEditedName}'`);
    expect(edited.toString("utf8")).toBe(productSource.replace(productRecord!, updatedRecord));
    expect(edited.toString("utf8")).toMatch(fileSchema);
    await action("undo");
    await expect.poll(historyCursor).toBe(productBaselineCursor);
    await expect(productField).toHaveValue(edition.entityOriginalName);
    expect(await exported()).toEqual(productBaseline);
    await action("redo");
    await expect.poll(historyCursor).toBe(productEditedCursor);
    await expect(productField).toHaveValue(edition.entityEditedName);
    expect(await exported()).toEqual(edited);

    await open(`reopened-${edition.schema}.ifc`, edited);
    await expect(editor).toBeVisible();
    const canvas = scope.locator("canvas[data-world-geometry-drawn]").last();
    await expect(canvas).toBeVisible();
    await expect(await selectProductName()).toHaveValue(edition.entityEditedName);
    await expect.poll(async () => distinctInteriorColors(await canvas.screenshot())).toBeGreaterThan(1);
    const reopenedDocument = await currentDocumentId();
    expect(reopenedDocument).toEqual(expect.any(String));
    expect(reopenedDocument).not.toBe(importedDocument);
    const reexported = await exported();
    expect(reexported).toEqual(edited);

    await create();
    await expect(editor).toBeVisible();
    expect(await currentDocumentId()).not.toBe(reopenedDocument);
    const blank = await exported();
    expect(blank.toString("utf8")).toMatch(fileSchema);
    expect(blank.toString("utf8")).toMatch(/\bDATA;\s*ENDSEC;/u);
    await expect.poll(() => scope.locator("canvas[data-world-geometry-drawn-ids]:visible").evaluateAll((canvases, product) =>
      canvases.some(canvas => JSON.parse(canvas.getAttribute("data-world-geometry-drawn-ids") ?? "[]").includes(product)),
    `ifc-${edition.productId}`)).toBe(false);
    await open(`blank-${edition.schema}.ifc`, blank);
    await expect(editor).toBeVisible();
    expect(await exported()).toEqual(blank);
    errors.stop();
    expect(errors.pageErrors).toEqual([]);
    expect(errors.consoleErrors).toEqual([]);
    expect(errors.refusedInputs).toEqual([]);
    expect(errors.resourceErrors).toEqual([]);
    expect(fallbackAssets).toEqual([]);
    const exportFile = process.env[`IFC_BROWSER_EXPORT_${edition.schema}`];
    if (exportFile) writeFileSync(exportFile, reexported);
  });

  test("VDI source correction is retained by the hosted editor", async ({ page }) => {
    test.setTimeout(TEST_TIMEOUT_MS);
    const errors = collectErrors(page);
    const pane = playPanes().find(item => item.variant === "vdi3805")!;
    await page.goto("./#vdi3805");
    expect(await waitForPaneShellOutcome(page, pane.variant)).toBe("ready");
    await dismissPaneIntroduction(page, pane);
    const scope = page.locator('[data-layered-pane="vdi3805"]');
    const input = scope.getByRole("textbox", { name: "700 · field 2", exact: true });
    const commit = async (control: typeof input, value: string) => {
      const after = await page.evaluate(() => (globalThis as typeof globalThis & { __semioInputLedger?: { issued: number } }).__semioInputLedger?.issued ?? 0);
      await control.fill(value);
      await control.press("Tab");
      const receipt = await page.waitForFunction(after => {
        type Entry = { inputSeq: number; action: string; outcome?: { kind: string } | null };
        const ledger = (globalThis as typeof globalThis & { __semioInputLedger?: { recent: readonly Entry[] } }).__semioInputLedger;
        return ledger?.recent.find(entry => entry.inputSeq > after && entry.action === "setField" && entry.outcome)?.outcome?.kind;
      }, after);
      try { expect(await receipt.jsonValue()).toBe("applied"); }
      finally { await receipt.dispose(); }
    };
    await expect(input).toHaveValue("1");
    await commit(input, "0");
    await expect(input).toHaveValue("0");
    await commit(input, "2");
    await waitForSurfaceSettlement(page, pane);
    await expect(input).toHaveValue("2");
    await expect(scope.getByText("Source records: 6", { exact: true })).toBeVisible();
    const family = scope.getByRole("textbox", { name: "Add source record by family", exact: true });
    await commit(family, "710.15");
    await expect(scope.getByText("Source records: 7", { exact: true })).toBeVisible();
    expect(await readFrameworkFaults(page, pane.variant)).toEqual([]);
    errors.stop();
    expect(errors.pageErrors).toEqual([]);
    expect(errors.consoleErrors).toEqual([]);
  });

  const generation3dLabels = productLabelCataloguesV1(fileURLToPath(new URL("../../../../", import.meta.url)), generation3dWorkflow.catalogues);
  for (const language of (["en", "de"] as const).map(code => ({ browser: generation3dWorkflow.browsers[code], ...Object.fromEntries(Object.entries(generation3dWorkflow.labels).map(([key, reference]) => [key, resolveLabelV1(generation3dLabels, reference, code)])) as Record<keyof typeof generation3dWorkflow.labels, string> }))) test.describe(`3d ${language.browser}`, () => {
  test.use({locale:language.browser});
  test("edit", async ({page},testInfo) => {
    test.setTimeout(TEST_TIMEOUT_MS);
    const errors = collectErrors(page);
    const variant = generation3dWorkflow.pane;
    const pane = playPanes().find(pane => pane.variant === variant)!;
    await page.goto(`./#${variant}`);
    expect(await waitForPaneShellOutcome(page, variant)).toBe("ready");
    await dismissPaneIntroduction(page, pane);
    const scope = page.locator(`[data-layered-pane="${variant}"]`);
    const inspectionTab = generation3dWorkflow.inspectionTab;
    const inspectionPanel = scope.locator(`[data-slot="panel"][data-active-tab-id="${inspectionTab}"][data-panel-visible="true"]`);
    if (!(await inspectionPanel.isVisible())) await scope.locator(`[id="${inspectionTab}"]`).click();
    const graph = scope.locator(generation3dWorkflow.graph).first();
    await expect(graph).toBeVisible();
    const host = JSON.parse((await graph.getAttribute("data-host-snapshot-json"))!) as {widgets: {kind:string;id:string;value?:number;max?:number;min?:number}[];synapses:{from:string;to:string;toPort:string}[]};
    const slider = host.widgets.find(widget => widget.kind === "inputSlider" && typeof widget.value === "number" && typeof widget.max === "number" && widget.value + generation3dWorkflow.increment <= widget.max);
    expect(slider, "curated generator must expose a real editable geometry parameter").toBeDefined();
    await graph.focus();
    for (let step = 0; step <= host.widgets.length; step++) {
      if ((await graph.getAttribute("data-diagram-focused-node")) === slider!.id) break;
      await graph.press(generation3dWorkflow.focusKey);
    }
    await expect(graph).toHaveAttribute("data-diagram-focused-node", slider!.id);
    await graph.press(generation3dWorkflow.selectKey);
    const controlSelector = `[data-ui-node-key="${generation3dWorkflow.controlKey}"]`;
    const control = scope.locator(controlSelector);
    const thumb = control.getByRole("slider");
    const sliderContent = scope.locator('[data-slot="slider-content"]').filter({ has: page.locator(controlSelector) });
    await expect(thumb).toBeVisible();
    await expect(thumb).toHaveAttribute("aria-label", language.valueLabel);
    await expect(thumb).toHaveAttribute("aria-valuenow", String(slider!.value));
    const world = page.locator(`[data-layered-pane="${variant}"] [data-meshes-json]`).first();
    expect((await paintWitness(page,variant)).painted).toBe(true);
    const beforeMeshes = await world.getAttribute("data-meshes-json");
    const canvas=world.locator("canvas").first();
    const beforePixels=await canvas.screenshot({path:testInfo.outputPath("before.png")});
    const changed = slider!.value! + generation3dWorkflow.increment;
    await sliderContent.locator('[data-slot="slider-value"]').press(generation3dWorkflow.editKey);
    const input = sliderContent.locator('input[type="number"]');
    await expect(input).toHaveValue(String(slider!.value));
    await input.fill(String(changed));
    await input.press(generation3dWorkflow.commitKey);
    const currentValue = async () => JSON.parse((await graph.getAttribute("data-host-snapshot-json"))!).widgets.find((widget:{id:string})=>widget.id===slider!.id).value;
    await expect.poll(currentValue).toBe(changed);
    await expect.poll(()=>world.getAttribute("data-meshes-json")).not.toBe(beforeMeshes);
    expect((await paintWitness(page, variant)).painted).toBe(true);
    const editedMeshes = await world.getAttribute("data-meshes-json");
    const changedPixels=await canvas.screenshot({path:testInfo.outputPath("edit.png")});
    expect(changedInteriorPixels(beforePixels,changedPixels),"the committed geometry edit must change physical interior canvas pixels").toBeGreaterThanOrEqual(generation3dWorkflow.gpu.minimumChangedInteriorPixels);
    await graph.focus();
    await graph.press(generation3dWorkflow.history.undo);
    await expect.poll(currentValue).toBe(slider!.value);
    await expect.poll(()=>world.getAttribute("data-meshes-json")).toBe(beforeMeshes);
    expect((await paintWitness(page,variant)).painted).toBe(true);
    const undoPixels=await canvas.screenshot({path:testInfo.outputPath("undo.png")});
    expect(changedInteriorPixels(changedPixels,undoPixels),"undo must visibly restore geometry").toBeGreaterThanOrEqual(generation3dWorkflow.gpu.minimumChangedInteriorPixels);
    await graph.press(generation3dWorkflow.history.redo);
    await expect.poll(currentValue).toBe(changed);
    await expect.poll(()=>world.getAttribute("data-meshes-json")).toBe(editedMeshes);
    expect((await paintWitness(page, variant)).painted).toBe(true);
    const redoPixels=await canvas.screenshot({path:testInfo.outputPath("redo.png")});
    expect(changedInteriorPixels(undoPixels,redoPixels),"redo must visibly repeat the edit").toBeGreaterThanOrEqual(generation3dWorkflow.gpu.minimumChangedInteriorPixels);
    const connection = host.synapses.find(wire => wire.from === slider!.id && host.widgets.some(widget => widget.id === wire.to && widget.kind === "neuron"));
    expect(connection, "selected geometry parameter must expose its actual connected operator").toBeDefined();
    await graph.focus();
    for (let step = 0; step <= host.widgets.length; step++) {
      if ((await graph.getAttribute("data-diagram-focused-node")) === connection!.to) break;
      await graph.press(generation3dWorkflow.focusKey);
    }
    await expect(graph).toHaveAttribute("data-diagram-focused-node", connection!.to);
    await graph.press(generation3dWorkflow.selectKey);
    const source = page.locator(`[data-layered-pane="${variant}"] [data-ui-node-key="${generation3dWorkflow.sourceNavigation.inputPrefix}${connection!.toPort}${generation3dWorkflow.sourceNavigation.controlSuffix}"]`);
    await expect(source).toBeVisible();
    const beforeInspection = JSON.parse((await graph.getAttribute("data-host-snapshot-json"))!);
    await source.click();
    await expect.poll(async()=>JSON.parse((await graph.getAttribute("data-selection-json"))!)[generation3dWorkflow.sourceNavigation.selectionField]).toEqual([slider!.id]);
    await expect(thumb).toBeVisible();
    await expect(thumb).toHaveAttribute("aria-valuenow", String(changed));
    const afterInspection = JSON.parse((await graph.getAttribute("data-host-snapshot-json"))!);
    for (const field of generation3dWorkflow.sourceNavigation.documentUnchanged) expect(afterInspection[field]).toEqual(beforeInspection[field]);
    errors.stop();
    expect(errors.pageErrors).toEqual([]);
    expect(errors.consoleErrors).toEqual([]);
    expect(errors.refusedInputs).toEqual([]);
  });

  test("analyze",async({page})=>{
    test.setTimeout(TEST_TIMEOUT_MS);const errors=collectErrors(page),variant=generation3dWorkflow.pane,pane=playPanes().find(pane=>pane.variant===variant)!;
    await page.goto(`./#${variant}`);expect(await waitForPaneShellOutcome(page,variant)).toBe("ready");await dismissPaneIntroduction(page,pane);expect((await paintWitness(page,variant)).painted).toBe(true);
    const graph=page.locator(`[data-layered-pane="${variant}"] ${generation3dWorkflow.graph}`).first();
    const snapshot=async()=>JSON.parse((await graph.getAttribute("data-host-snapshot-json"))!) as {widgets:{id:string;kind:string;neuronKind?:string}[];synapses:{from:string;to:string;toPort:string}[]};
    const before=await snapshot();let sourceId:string|undefined;let button=page.locator(`[data-layered-pane="${variant}"] [data-ui-node-key$="${generation3dWorkflow.analysis.buttonSuffix}"]`).first();
    await graph.focus();for(let step=0;step<=before.widgets.length;step++){await graph.press(generation3dWorkflow.focusKey);await graph.press(generation3dWorkflow.selectKey);if(await button.isVisible()){sourceId=(await graph.getAttribute("data-diagram-focused-node"))!;break;}}
    expect(sourceId,"curated actual inference must offer a compatible successful shape output").toBeDefined();await expect(button).toBeEnabled();await button.click();
    await expect.poll(async()=>{const current=await snapshot();return current.widgets.length;}).toBe(before.widgets.length+1);
    const created=await snapshot(),added=created.widgets.filter(widget=>!before.widgets.some(original=>original.id===widget.id));expect(added).toHaveLength(1);expect(added[0]!.neuronKind).toBe(generation3dWorkflow.analysis.operator);
    const wires=created.synapses.filter(wire=>!before.synapses.some(original=>JSON.stringify(original)===JSON.stringify(wire)));expect(wires).toHaveLength(1);expect(wires[0]).toMatchObject({from:sourceId,to:added[0]!.id,toPort:generation3dWorkflow.analysis.targetPort});
    for(const original of before.widgets)expect(created.widgets.find(widget=>widget.id===original.id)).toEqual(original);for(const original of before.synapses)expect(created.synapses).toContainEqual(original);
    await graph.focus();for(let step=0;step<=created.widgets.length;step++){if((await graph.getAttribute("data-diagram-focused-node"))===added[0]!.id)break;await graph.press(generation3dWorkflow.focusKey);}await expect(graph).toHaveAttribute("data-diagram-focused-node",added[0]!.id);await graph.press(generation3dWorkflow.selectKey);
    const volume=page.locator(`[data-layered-pane="${variant}"] [data-ui-node-key="${generation3dWorkflow.analysis.outputKey}"]`);await expect(volume).toBeVisible();const actualVolume=async()=>{const text=await volume.textContent();if(text===null||/(stale|pending|error|veraltet|Fehler)/i.test(text))return null;const match=text.match(/:\s*(-?\d+(?:\.\d+)?(?:e[+-]?\d+)?)/i);return match?Number(match[1]):null;};await expect.poll(actualVolume).not.toBeNull();const measured=await actualVolume();expect(Number.isFinite(measured)).toBe(true);expect(measured!).toBeGreaterThanOrEqual(generation3dWorkflow.analysis.minimumVolume);
    await graph.focus();await graph.press(generation3dWorkflow.history.undo);await expect.poll(snapshot).toEqual(before);await graph.press(generation3dWorkflow.history.redo);await expect.poll(snapshot).toEqual(created);
    errors.stop();expect(errors.pageErrors).toEqual([]);expect(errors.consoleErrors).toEqual([]);expect(errors.refusedInputs).toEqual([]);expect(errors.resourceErrors).toEqual([]);
  });


  test("cancel",async({page})=>{
    test.setTimeout(TEST_TIMEOUT_MS);
    const errors=collectErrors(page),variant=generation3dWorkflow.pane,pane=playPanes().find(pane=>pane.variant===variant)!,law=generation3dWorkflow.cancel;
    await page.goto(`./#${variant}`);expect(await waitForPaneShellOutcome(page,variant)).toBe("ready");await dismissPaneIntroduction(page,pane);expect((await paintWitness(page,variant)).painted).toBe(true);
    const scope=page.locator(`[data-layered-pane="${variant}"]`),graph=scope.locator(generation3dWorkflow.graph).first();
    const snapshot=async()=>JSON.parse((await graph.getAttribute("data-host-snapshot-json"))!) as {widgets:{neuronKind?:string}[];synapses:unknown[]};
    await scope.locator(`[id="${law.examplePicker}"]`).click();await page.getByRole("option",{name:language.cancelExampleLabel,exact:true}).click();
    await expect.poll(async()=>(await snapshot()).widgets.some(widget=>widget.neuronKind===law.sourceOperator)).toBe(true);
    const status=scope.locator('[data-slot="world-compute-status"][aria-busy="true"]').first();
    const button=status.getByRole("button",{name:language.cancelLabel,exact:true});
    let identity="",started=0,firstDone=0,latestDone=0,observations=0;
    await expect.poll(async()=>{
      if(!await button.isVisible())return false;
      const [run,generation,done,total]=await Promise.all([button.getAttribute("data-cancel-run-id"),button.getAttribute("data-cancel-generation"),status.getAttribute("data-compute-units-done"),status.getAttribute("data-compute-units-total")]);
      if(run===null||generation===null||done===null||total===null||! /^[1-9]\d*$/.test(run)||BigInt(run)>0xffffffffffffffffn||! /^\d+$/.test(generation)||Number(generation)>0xffffffff)return false;
      const next=`${run}:${generation}`,completed=Number(done),extent=Number(total);
      if(!Number.isSafeInteger(completed)||!Number.isSafeInteger(extent)||completed<0||extent<=completed)return false;
      if(next!==identity){identity=next;started=Date.now();firstDone=completed;observations=0;}latestDone=completed;observations++;
      return observations>=law.minimumObservations&&completed>firstDone&&Date.now()-started>=law.minimumElapsedMilliseconds;
    },{timeout:SHELL_READY_TIMEOUT_MS,intervals:[50,100,150]}).toBe(true);
    const [run,generation]=identity.split(":");await expect(button).toHaveAttribute("data-cancel-action",law.action);await expect(button).toHaveAttribute("data-cancel-run-id",run!);await expect(button).toHaveAttribute("data-cancel-generation",generation!);
    const before=await snapshot();await button.click();
    const terminal=scope.locator(`[data-slot="world-compute-status"][data-compute-phase="${law.terminalPhase}"]`).first();await expect(terminal).toBeVisible();await expect(terminal).not.toHaveAttribute("aria-busy","true");await expect(terminal.locator('[data-slot="world-compute-cancel"]')).toHaveCount(0);
    const after=await snapshot();for(const field of law.documentUnchanged)expect(after[field as keyof typeof after]).toEqual(before[field as keyof typeof before]);
    errors.stop();expect(errors.pageErrors).toEqual([]);expect(errors.consoleErrors).toEqual([]);expect(errors.refusedInputs).toEqual([]);expect(errors.resourceErrors).toEqual([]);
  });

  });

  for (const language of formsWorkflow.locales) test.describe(`forms ${language.browser}`, () => {
    test.use({ locale: language.browser });

    test("authoring", async ({ page }) => {
      test.setTimeout(TEST_TIMEOUT_MS);
      const errors = collectErrors(page), pane = playPanes().find(pane => pane.variant === formsWorkflow.pane)!;
      await page.goto(`./#${pane.variant}`);
      expect(await waitForPaneShellOutcome(page, pane.variant)).toBe("ready");
      await dismissPaneIntroduction(page, pane);
      const scope = page.locator(`[data-layered-pane="${pane.variant}"]`);
      const builder = scope.locator('[data-surface-id="forms.play.blueprint"]');
      const original = builder.locator('[data-block-id="name"]');
      await expect(original).toBeVisible();
      await original.locator('button[aria-pressed]').click();
      const label = scope.locator(`[data-ui-node-key="${formsWorkflow.controls.questionLabel}"]`);
      await expect(label).toBeVisible();
      await label.fill(formsWorkflow.questionLabel);
      await label.press("Enter");
      await expect(original).toContainText(formsWorkflow.questionLabel);
      const title = scope.locator(`[data-ui-node-key="${formsWorkflow.controls.title}"]`);
      await expect(title).toHaveAttribute("aria-label", language.title);
      await title.fill(formsWorkflow.title);
      await title.press("Enter");
      const cards = builder.locator('[data-block-id]'), before = await cards.count();
      const originalIds = await cards.evaluateAll(elements => elements.map(element => element.getAttribute("data-block-id")));
      await builder.locator(`[data-block-kind="${formsWorkflow.addedKind}"]`).click();
      await expect(cards).toHaveCount(before + 1);
      const addedId = (await cards.evaluateAll(elements => elements.map(element => element.getAttribute("data-block-id")))).find(id => !originalIds.includes(id));
      expect(addedId).toBeTruthy();
      const added = builder.locator(`[data-block-id="${addedId}"]`);
      await added.getByRole("button", { name: /^(Delete|Löschen):/ }).click();
      await expect(cards).toHaveCount(before);
      for (const step of roleContract.steps) {
        await scope.locator(`[id="${step.controlId}"]`).click();
        await waitForSurfaceSettlement(page, pane);
        await dismissPaneIntroduction(page, pane);
        if (step.role === "viewer") {
          await expect(scope.getByRole("slider", { name: formsWorkflow.extension.label, exact: true })).toBeDisabled();
          const run = scope.getByRole("button", { name: language.run, exact: true });
          await expect(run).toBeEnabled();
          await run.click();
          await expect.poll(async () => {
            const meshes = await scope.locator("[data-meshes-json]").first().getAttribute("data-meshes-json");
            return meshes === null ? 0 : (JSON.parse(meshes) as unknown[]).length;
          }).toBeGreaterThan(0);
        }
      }
      await expect(title).toHaveValue(formsWorkflow.title);
      await expect(builder.locator('[data-block-id="name"]')).toContainText(formsWorkflow.questionLabel);
      await expect(builder.locator(`[data-block-id="${addedId}"]`)).toHaveCount(0);
      errors.stop();
      expect(errors.pageErrors).toEqual([]);
      expect(errors.consoleErrors).toEqual([]);
      expect(errors.refusedInputs).toEqual([]);
      expect(errors.resourceErrors).toEqual([]);
    });

    test("source refusal", async ({ page }) => {
      test.setTimeout(TEST_TIMEOUT_MS);
      const fixture = JSON.parse(readFileSync(join(import.meta.dirname, "../../../..", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/🧪️tests/🧫️fixtures/📄️value-source/🔣️.json"), "utf8")) as { encodingBoundaries: { unit: string; repeat: number }; refusalLocales: { locale: string; message: string; discard: string }[] };
      const labels = fixture.refusalLocales.find(row => row.locale === language.browser.slice(0, 2))!;
      const accepted = fixture.encodingBoundaries.unit.repeat(fixture.encodingBoundaries.repeat), refused = accepted + "x";
      const flow = JSON.parse(readFileSync(join(import.meta.dirname, "../../../..", formsWorkflow.flowFixture), "utf8")), source = JSON.stringify(flow.snapshot);
      const errors = collectErrors(page), pane = playPanes().find(pane => pane.variant === formsWorkflow.pane)!;
      await page.goto(`./#${pane.variant}`);
      expect(await waitForPaneShellOutcome(page, pane.variant)).toBe("ready");
      await dismissPaneIntroduction(page, pane);
      const scope = page.locator(`[data-layered-pane="${pane.variant}"]`), id = await authorFormsFlow(page, scope, formsWorkflow.flowKind, source, language.flowDocument);
      const editor = scope.getByRole("textbox", { name: language.flowDocument, exact: true }), host = editor.locator('xpath=ancestor::*[contains(@class,"semio-text-editor-host")][1]');
      await replaceEditorText(page, editor, refused);
      await expect(host.getByRole("alert")).toHaveText(labels.message);
      await expect(editor).toHaveAttribute("aria-invalid", "true");
      await expect(editor).toHaveValue(refused);
      await replaceEditorText(page, editor, accepted);
      await expect(host.getByRole("alert")).toHaveCount(0);
      await expect(editor).toHaveValue(accepted);
      const builder = scope.locator('[data-surface-id="forms.play.blueprint"]');
      await builder.locator('[data-block-id="name"] button[aria-pressed]').click();
      await builder.locator(`[data-block-id="${id}"] button[aria-pressed]`).click();
      await expect(editor.locator("..")).toHaveAttribute("data-text-editor-ready", "true");
      await expect(editor).toHaveValue(accepted);
      await replaceEditorText(page, editor, source);
      await expect(scope.locator(`[data-ui-node-key="forms-try.${id}"]`).getByRole("slider", { name: "Amount", exact: true })).toHaveAttribute("aria-valuenow", "2");
      await replaceEditorText(page, editor, refused);
      await expect(host.getByRole("alert")).toHaveText(labels.message);
      await host.getByRole("button", { name: labels.discard, exact: true }).click();
      await expect(editor).toHaveValue(source);
      await expect(host.getByRole("alert")).toHaveCount(0);
      errors.stop();
      expect(errors.pageErrors).toEqual([]);
      expect(errors.consoleErrors).toEqual([]);
      expect(errors.refusedInputs).toEqual([]);
      expect(errors.resourceErrors).toEqual([]);
    });

    test("long answer", async ({ page }) => {
      test.setTimeout(TEST_TIMEOUT_MS);
      const fixtureRoot = join(import.meta.dirname, "../../../..", "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🧪️tests/🧫️fixtures");
      const fixture = JSON.parse(readFileSync(join(fixtureRoot, "📝️answer.json"), "utf8")) as { answer: { unit: string; repeat: number; bytes: number; sha256: string }; kinds: string[] };
      const schema = JSON.parse(readFileSync(join(fixtureRoot, "📝️answer.schema.json"), "utf8"));
      expect(new Ajv2020({ strict: true }).validate(schema, fixture)).toBe(true);
      const answer = fixture.answer.unit.repeat(fixture.answer.repeat);
      expect(Buffer.byteLength(answer)).toBe(fixture.answer.bytes);
      expect(answer).toBe("ä🧱".repeat(800));
      expect(Buffer.byteLength(answer)).toBeGreaterThan(4096);
      const errors = collectErrors(page), pane = playPanes().find(pane => pane.variant === formsWorkflow.pane)!;
      await page.goto(`./#${pane.variant}`);
      expect(await waitForPaneShellOutcome(page, pane.variant)).toBe("ready");
      await dismissPaneIntroduction(page, pane);
      const scope = page.locator(`[data-layered-pane="${pane.variant}"]`), builder = scope.locator("[data-surface-id=\"forms.play.blueprint\"]");
      const ids: string[] = [];
      for (const kind of fixture.kinds) {
        await builder.locator("[data-block-id=\"name\"] button[aria-pressed]").click();
        const cards = builder.locator("[data-block-id]"), before = await cards.evaluateAll(elements => elements.map(element => element.getAttribute("data-block-id")));
        await builder.locator(`[data-block-kind="${kind}"]`).click();
        await expect(cards).toHaveCount(before.length + 1);
        const id = (await cards.evaluateAll(elements => elements.map(element => element.getAttribute("data-block-id")))).find(id => !before.includes(id))!;
        ids.push(id);
        const input = scope.locator(`[data-ui-node-key="forms-try.${id}.input"]`).getByRole("textbox");
        await replaceEditorText(page, input, answer);
        await builder.locator("[data-block-id=\"name\"] button[aria-pressed]").click();
        await expect(input).toHaveValue(answer);
      }
      await scope.locator(`[data-ui-node-key="${formsWorkflow.controls.next}"]`).click();
      await scope.locator(`[data-ui-node-key="${formsWorkflow.controls.submit}"]`).click();
      await expect(scope.locator(`[data-ui-node-key="${formsWorkflow.controls.submitted}"]`)).toHaveText(language.submitted);
      await scope.locator("[id=\"playground.navbar.modes.responses\"]").click();
      for (const id of ids) {
        const saved = scope.locator(`[data-ui-node-key="${id}.answer"]`).getByRole("textbox");
        await expect(saved.locator("..")).toHaveAttribute("data-text-editor-ready", "true");
        await expect(saved).toHaveValue(answer);
        await expect(saved).toHaveJSProperty("readOnly", true);
        await expect(saved).not.toBeEditable();
      }
      errors.stop();
      expect(errors.pageErrors).toEqual([]);
      expect(errors.consoleErrors).toEqual([]);
      expect(errors.refusedInputs).toEqual([]);
      expect(errors.resourceErrors).toEqual([]);
    });

    test("flow isolation", async ({ page }) => {
      test.setTimeout(TEST_TIMEOUT_MS);
      const errors = collectErrors(page), pane = playPanes().find(pane => pane.variant === formsWorkflow.pane)!;
      const flow = JSON.parse(readFileSync(join(import.meta.dirname, "../../../..", formsWorkflow.flowFixture), "utf8")) as { snapshot: { widgets: { id: string; value?: number; text?: string }[] }; parameters: { amount: number; message: string } };
      const source = JSON.stringify(flow.snapshot, null, 2);
      expect(Buffer.byteLength(source)).toBeGreaterThan(600);
      const initial = flow.snapshot.widgets.find(widget => widget.id === "amount")!.value!;
      await page.goto(`./#${pane.variant}`);
      expect(await waitForPaneShellOutcome(page, pane.variant)).toBe("ready");
      await dismissPaneIntroduction(page, pane);
      const scope = page.locator(`[data-layered-pane="${pane.variant}"]`), builder = scope.locator('[data-surface-id="forms.play.blueprint"]');
      const ids: string[] = [];
      for (const value of [flow.parameters.amount, initial]) {
        await builder.locator('[data-block-id="name"] button[aria-pressed]').click();
        const before = await builder.locator('[data-block-id]').evaluateAll(elements => elements.map(element => element.getAttribute("data-block-id")));
        await builder.locator(`[data-block-kind="${formsWorkflow.flowKind}"]`).click();
        await expect(builder.locator('[data-block-id]')).toHaveCount(before.length + 1);
        const id = (await builder.locator('[data-block-id]').evaluateAll(elements => elements.map(element => element.getAttribute("data-block-id")))).find(id => !before.includes(id))!;
        expect(id).toBeTruthy();
        ids.push(id);
        await builder.locator(`[data-block-id="${id}"] button[aria-pressed]`).click();
        const document = scope.getByRole("textbox", { name: language.flowDocument, exact: true });
        await expect(document.locator("..")).toHaveAttribute("data-text-editor-ready", "true");
        await expect(document).toBeEditable();
        await document.focus();
        await document.press("ControlOrMeta+A");
        await page.keyboard.insertText(source);
        await expect(document).toHaveValue(source);
        const field = scope.locator(`[data-ui-node-key="forms-try.${id}"]`), amount = field.getByRole("slider", { name: "Amount", exact: true });
        await expect(amount).toHaveAttribute("aria-valuenow", String(initial));
        await amount.focus();
        for (let current = initial; current < value; current++) {
          await amount.press("ArrowRight");
          await expect(amount).toHaveAttribute("aria-valuenow", String(current + 1));
        }
        await expect(amount).toHaveAttribute("aria-valuenow", String(value));
        const message = field.getByRole("textbox", { name: "Message", exact: true });
        await expect(message.locator("..")).toHaveAttribute("data-text-editor-ready", "true");
        await expect(message).toHaveValue(flow.snapshot.widgets.find(widget => widget.id === "message")!.text!);
        if (value === flow.parameters.amount) {
          await message.focus();
          await message.press("ControlOrMeta+A");
          await page.keyboard.insertText(flow.parameters.message);
          await expect(message).toHaveValue(flow.parameters.message);
        }
        await field.getByRole("button", { name: language.run, exact: true }).click();
        const output = field.locator('[data-ui-node-key="embedded-flow.output.answer"]');
        await expect(output).toContainText("answer");
        await expect(output.getByText(String(value), { exact: true })).toBeVisible();
      }
      await expect(scope.locator(`[data-ui-node-key="forms-try.${ids[0]}"]`).getByRole("textbox", { name: "Message", exact: true })).toHaveValue(flow.parameters.message);
      expect(new Set(ids).size).toBe(2);
      await expect(scope.locator(`[data-ui-node-key="forms-try.${ids[0]}"] [data-ui-node-key="embedded-flow.output.answer"]`).getByText(String(flow.parameters.amount), { exact: true })).toBeVisible();
      await expect(scope.locator(`[data-ui-node-key="forms-try.${ids[1]}"] [data-ui-node-key="embedded-flow.output.answer"]`).getByText(String(initial), { exact: true })).toBeVisible();
      errors.stop();
      expect(errors.pageErrors).toEqual([]);
      expect(errors.consoleErrors).toEqual([]);
      expect(errors.refusedInputs).toEqual([]);
      expect(errors.resourceErrors).toEqual([]);
    });

    test("windows", async ({ page }) => {
      test.setTimeout(TEST_TIMEOUT_MS);
      const errors = collectErrors(page), pane = playPanes().find(pane => pane.variant === formsWorkflow.pane)!;
      const flow = JSON.parse(readFileSync(join(import.meta.dirname, "../../../..", formsWorkflow.flowFixture), "utf8"));
      await page.goto(`./#${pane.variant}`);
      expect(await waitForPaneShellOutcome(page, pane.variant)).toBe("ready");
      await dismissPaneIntroduction(page, pane);
      const scope = page.locator(`[data-layered-pane="${pane.variant}"]`);
      const id = await authorFormsFlow(page, scope, formsWorkflow.flowKind, JSON.stringify(flow.snapshot), language.flowDocument);
      const fieldKey = `forms-try.${id}`, initialField = scope.locator(`[data-ui-node-key="${fieldKey}"]`);
      const firstId = await initialField.locator("xpath=ancestor::*[@data-slot=\"window\"][1]").getAttribute("id");
      expect(firstId).toBeTruthy();
      const first = scope.locator(`[data-slot="window"][id="${firstId}"]`), firstField = first.locator(`[data-ui-node-key="${fieldKey}"]`);
      const firstSlider = firstField.getByRole("slider", { name: "Amount", exact: true });
      await firstSlider.focus();
      for (let value = 3; value <= 7; value++) { await firstSlider.press("ArrowRight"); await expect(firstSlider).toHaveAttribute("aria-valuenow", String(value)); }
      await firstField.getByRole("button", { name: language.run, exact: true }).click();
      await expect(firstField.locator("[data-ui-node-key=\"embedded-flow.output.answer\"]").getByText("7", { exact: true })).toBeVisible();
      const ids = cancellationWorkflow.windowUi;
      await scope.locator(`[id="${ids.tab}"]`).click();
      await scope.locator(`[id="${ids.group}"]`).click();
      const template = scope.locator(`[id="${ids.template}"]`);
      await expect(template).toHaveAttribute("draggable", "true");
      const box = await first.boundingBox();
      expect(box).not.toBeNull();
      await template.dragTo(first, { targetPosition: { x: box!.width - 3, y: box!.height / 2 } });
      await expect(scope.locator(`[data-slot="window"]:has([data-ui-node-key="${fieldKey}"])`)).toHaveCount(2);
      const second = scope.locator(`[data-slot="window"]:not([id="${firstId}"]):has([data-ui-node-key="${fieldKey}"])`), secondField = second.locator(`[data-ui-node-key="${fieldKey}"]`);
      const secondSlider = secondField.getByRole("slider", { name: "Amount", exact: true });
      await expect(secondSlider).toHaveAttribute("aria-valuenow", "2");
      await secondSlider.focus();
      for (let value = 3; value <= 4; value++) { await secondSlider.press("ArrowRight"); await expect(secondSlider).toHaveAttribute("aria-valuenow", String(value)); }
      await secondField.getByRole("button", { name: language.run, exact: true }).click();
      await expect(secondField.locator("[data-ui-node-key=\"embedded-flow.output.answer\"]").getByText("4", { exact: true })).toBeVisible();
      await expect(firstSlider).toHaveAttribute("aria-valuenow", "7");
      await expect(firstField.locator("[data-ui-node-key=\"embedded-flow.output.answer\"]").getByText("7", { exact: true })).toBeVisible();
      errors.stop();
      expect(errors.pageErrors).toEqual([]);
      expect(errors.consoleErrors).toEqual([]);
      expect(errors.refusedInputs).toEqual([]);
      expect(errors.resourceErrors).toEqual([]);
    });

    test("cancel", async ({ page }) => {
      test.setTimeout(TEST_TIMEOUT_MS);
      const errors = collectErrors(page), pane = playPanes().find(pane => pane.variant === formsWorkflow.pane)!;
      const source = JSON.stringify(cancellationWorkflow.snapshot), labels = cancellationWorkflow.locales[language.browser as keyof typeof cancellationWorkflow.locales];
      expect(Buffer.byteLength(source)).toBeLessThanOrEqual(16_384);
      await page.goto(`./#${pane.variant}`);
      expect(await waitForPaneShellOutcome(page, pane.variant)).toBe("ready");
      await dismissPaneIntroduction(page, pane);
      const scope = page.locator(`[data-layered-pane="${pane.variant}"]`);
      const id = await authorFormsFlow(page, scope, cancellationWorkflow.questionKind, source, language.flowDocument);
      const field = scope.locator(`[data-ui-node-key="forms-try.${id}"]`), run = field.getByRole("button", { name: language.run, exact: true }), cancel = field.getByRole("button", { name: labels.cancel, exact: true });
      await expect(cancel).toBeDisabled();
      await run.click();
      await expect(run).toBeDisabled();
      await expect(cancel).toBeEnabled();
      await cancel.click();
      await expect(field.locator("[data-ui-node-key=\"embedded-flow.status\"]")).toContainText(labels.stopped);
      await expect(run).toBeEnabled();
      await expect(cancel).toBeDisabled();
      await run.click();
      const heights = cancellationWorkflow.snapshot.widgets.filter(widget => widget.id.endsWith("-height")).map(widget => Number("value" in widget ? widget.value : NaN)).sort((a, b) => a - b);
      expect(heights).toHaveLength(4);
      await expect.poll(() => worldMeshHeights(field), { timeout: 60_000 }).toEqual(heights);
      await expect(run).toBeEnabled();
      errors.stop();
      expect(errors.pageErrors).toEqual([]);
      expect(errors.consoleErrors).toEqual([]);
      expect(errors.refusedInputs).toEqual([]);
      expect(errors.resourceErrors).toEqual([]);
    });

    test("submission", async ({ page }) => {
      test.setTimeout(TEST_TIMEOUT_MS);
      const errors = collectErrors(page), pane = playPanes().find(pane => pane.variant === formsWorkflow.pane)!;
      await page.goto(`./#${pane.variant}`);
      expect(await waitForPaneShellOutcome(page, pane.variant)).toBe("ready");
      await dismissPaneIntroduction(page, pane);
      const scope = page.locator(`[data-layered-pane="${pane.variant}"]`);
      const control = (key: string) => scope.locator(`[data-ui-node-key="${key}"]`);
      const name = control(formsWorkflow.controls.name).getByRole("textbox"), next = control(formsWorkflow.controls.next);
      await expect(name).toBeVisible();
      await replaceEditorText(page, name, "");
      await expect(next).toBeDisabled();
      await replaceEditorText(page, name, formsWorkflow.answer);
      await expect(next).toHaveAccessibleName(language.next);
      await expect(next).toBeEnabled();
      await next.click();
      const height = scope.getByRole("slider", { name: formsWorkflow.extension.label, exact: true });
      await expect(height).toHaveAttribute("aria-valuenow", String(formsWorkflow.extension.initial));
      await scope.getByRole("button", { name: language.run, exact: true }).click();
      await expect.poll(() => worldMeshHeights(scope), { timeout: 60_000 }).toEqual([formsWorkflow.extension.initial]);
      const initialGeometry = await scope.locator("[data-meshes-json]").first().getAttribute("data-meshes-json");
      await height.focus();
      await height.press(formsWorkflow.extension.key);
      await expect(height).toHaveAttribute("aria-valuenow", String(formsWorkflow.extension.changed));
      await scope.getByRole("button", { name: language.run, exact: true }).click();
      await expect.poll(() => worldMeshHeights(scope), { timeout: 60_000 }).toEqual([formsWorkflow.extension.changed]);
      await expect(scope.locator("[data-meshes-json]").first()).not.toHaveAttribute("data-meshes-json", initialGeometry!);
      const submit = control(formsWorkflow.controls.submit);
      await expect(submit).toHaveAccessibleName(language.submit);
      await expect(submit).toBeEnabled();
      await submit.click();
      await expect(control(formsWorkflow.controls.submitted)).toHaveText(language.submitted);
      await control(formsWorkflow.controls.respondAgain).click();
      await expect(name).toHaveValue("Column A");
      await scope.locator('[id="playground.navbar.modes.responses"]').click();
      const responses = control("forms-responses.items");
      await expect(responses).toContainText(`${language.responses} (1)`);
      await expect(responses).toContainText(formsWorkflow.answer);
      await expect(responses).toContainText(String(formsWorkflow.extension.changed));
      await scope.locator('[id="playground.navbar.modes.blueprint"]').click();
      await expect(name).toBeVisible();
      await scope.locator('[id="playground.navbar.modes.responses"]').click();
      await expect(responses).toContainText(`${language.responses} (1)`);
      await expect(responses).toContainText(formsWorkflow.answer);
      await expect(responses).toContainText(String(formsWorkflow.extension.changed));
      errors.stop();
      expect(errors.pageErrors).toEqual([]);
      expect(errors.consoleErrors).toEqual([]);
      expect(errors.refusedInputs).toEqual([]);
      expect(errors.resourceErrors).toEqual([]);
    });
  });

  test.describe("language", () => {
    test.use({locale:"fr-FR"});
    test("choose", async ({page}) => {
      test.setTimeout(TEST_TIMEOUT_MS);
      await page.goto("./#generation3d");
      await expect(page.locator('[data-slot="play-language-choice"]')).toBeVisible();
      await expect(page.getByRole("button", {name:"English", exact:true})).toBeVisible();
      await page.getByRole("button", {name:"Deutsch", exact:true}).click();
      expect(await waitForPaneShellOutcome(page, "generation3d")).toBe("ready");
      await expect(page.locator('[data-slot="play-language-choice"]')).toHaveCount(0);
      await expect(page.locator("html")).toHaveAttribute("lang", "de");
    });
  });

  test("renders GIS Terrain relief and geographic overlays in editor and viewer", async ({ page }) => {
    test.setTimeout(TEST_TIMEOUT_MS);
    const heightmap = new PNG({ width: 256, height: 256 });
    for (let row = 0; row < heightmap.height; row += 1) {
      for (let col = 0; col < heightmap.width; col += 1) {
        const height = 155 + Math.round(25 * Math.sin(row / 18) * Math.cos(col / 24));
        heightmap.data.set([128, height, 0, 255], (row * heightmap.width + col) * 4);
      }
    }
    let tileRequests = 0;
    const dem = PNG.sync.write(heightmap);
    await page.route("https://s3.amazonaws.com/elevation-tiles-prod/terrarium/**/*.png", async route => {
      tileRequests += 1;
      await route.fulfill({ body: dem, contentType: "image/png", headers: { "access-control-allow-origin": "*" } });
    });
    await page.goto("./#gis3d");
    expect(await waitForPaneShellOutcome(page, "gis3d")).toBe("ready");
    await dismissPaneIntroduction(page, { variant: "gis3d", label: "Terrain" });
    const shell = page.locator('[data-shell-id="gis3d"]');
    const world = shell.locator(".semio-world-3d-host");
    const checkTerrain = async () => {
      await expect(world.getByRole("link", { name: "Mapzen Terrain Tiles" })).toBeVisible();
      await expect(world.locator('[data-slot="terrain-feature-list"] li')).toHaveText(["Institut de Botanique", "Lycée Block 3000", "Sart Tilman", "Sart Tilman"]);
      await expect.poll(() => tileRequests).toBeGreaterThan(0);
      const canvas = world.locator("canvas").first();
      await expect.poll(async () => {
        const { data } = PNG.sync.read(await canvas.screenshot());
        let pin = false;
        let route = false;
        let boundary = false;
        let terrain = 0;
        for (let index = 0; index < data.length; index += 4) {
          const [red, green, blue] = [data[index]!, data[index + 1]!, data[index + 2]!];
          pin ||= red > 230 && green > 185 && blue < 120;
          route ||= Math.abs(red - 247) <= 2 && Math.abs(green - 244) <= 2 && Math.abs(blue - 232) <= 2;
          boundary ||= red < 145 && green > 175 && blue > 195;
          if (green > red + 8 && red > blue + 8) terrain += 1;
        }
        return pin && route && boundary && terrain > 100;
      }, { timeout: 30_000 }).toBe(true);
    };
    await checkTerrain();
    const viewer = roleContract.steps.find(step => step.role === "viewer");
    if (!viewer) throw new Error("Viewer role is missing");
    await shell.locator(`[id="${viewer.controlId}"]`).click();
    await expect(shell.locator('[aria-pressed="true"][data-role][data-app-id]')).toHaveAttribute("data-role", "viewer");
    await waitForSurfaceSettlement(page, { variant: "gis3d", label: "Terrain" });
    await dismissPaneIntroduction(page, { variant: "gis3d", label: "Terrain" });
    await checkTerrain();
  });

  for (const pane of playPanes()) {
    test(`boots ${pane.label} (${pane.variant})`, async ({ page }) => {
      test.setTimeout(TEST_TIMEOUT_MS);
      const errors = collectErrors(page);
      const fallbackAssets = collectSpaFallbackAssets(page);
      await page.goto(`./#${pane.variant}`);
      const outcome = await waitForPaneShellOutcome(page, pane.variant);
      const detail = await page.evaluate(id => (document.querySelector(`[data-shell-id="${id}"]`) as HTMLElement | null)?.dataset.shellError ?? "", pane.variant);
      expect(outcome, `${pane.variant} shell outcome ${detail}`).toBe("ready");
      await page.waitForLoadState("networkidle");
      await page.waitForTimeout(BOOT_SETTLE_MS);
      await expect(page.locator(`[data-layered-pane="${pane.variant}"] [data-layered-pane-error]`)).toHaveCount(0);
      await expect(page.locator("[data-layered-overview-button]")).toBeVisible();
      expect(errors.pageErrors).toEqual([]);
      expect(errors.consoleErrors).toEqual([]);
      expect(errors.resourceErrors).toEqual([]);
      expect(errors.refusedInputs).toEqual([]);

      const fixture = page.locator(`[data-layered-pane="${pane.variant}"] [id="playground.navbar.fixture"]`);
      if (pane.exampleLabel !== undefined && (await fixture.count()) > 0) {
        await expect(fixture, `${pane.variant} chrome must name its curated example ${pane.example}`).toHaveText(pane.exampleLabel);
      }

      const witness = await paintWitness(page, pane.variant);
      expect(witness.painted, `${pane.variant} paints nothing — ${witness.detail}`).toBe(true);
      if (RELEASE_RUN) await expectReleaseVisibleContent(page, pane.variant);
      await dismissPaneIntroduction(page, pane);
      await exerciseCuratedExample(page, pane);
      await exerciseSurfaceRoundTrip(page, pane);
      await page.locator("[data-layered-overview-button]").click();
      await expect(page.locator("[data-layered-overlay]")).toBeVisible();
      errors.stop();
      expect(errors.pageErrors).toEqual([]);
      expect(errors.consoleErrors).toEqual([]);
      expect(errors.refusedInputs).toEqual([]);
      expect(errors.resourceErrors).toEqual([]);
      expect(fallbackAssets, `${pane.variant} assets answered by the SPA fallback`).toEqual([]);
    });
  }
});
