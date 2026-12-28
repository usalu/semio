/** 🎭️ End-to-end acceptance of Flow in a running app, through keyboard, pointer and search only.
 *
 * `repo tools exec --light bun -- <ticket>/flow-acceptance.ts <origin> [--only=a,b,…] [--locale=en,de]`
 * `repo tools exec --light bun -- <ticket>/flow-acceptance.ts --candidate=<published-folder> [--browser-channel=chrome]`
 * `repo tools exec --light bun -- <ticket>/flow-acceptance.ts --mobile-candidate=<published-folder> [--browser-channel=chrome]`
 * `repo tools exec --light bun -- <ticket>/flow-acceptance.ts --note-candidate=<published-folder> [--browser-channel=chrome]`
 * `repo tools exec --light bun -- <ticket>/flow-acceptance.ts --dry-run`
 *
 * Every case starts from an empty browser profile and creates everything it needs.
 *
 * Exit code 1 when any case fails. Pictures and `report.json` go to `🗑️generated/acceptance`. */
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, realpath, rename, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import type { BrowserContext, Locator, Page } from "playwright";
import { contentHostsDe, contentHostsEn } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts";
import fixture from "../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🧫️fixtures/🌊️flow/🔣️.json" with { type: "json" };
import graphEmptyLabels from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🫥️empty-hint/🗣️labels/🔣️.json" with { type: "json" };
import localDocuments from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗂️local-documents/🧫️fixtures/🔣️.json" with { type: "json" };
import newDocument from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🆕️new-document/🧫️fixtures/🔣️.json" with { type: "json" };
import { serveFlowSiteV1 } from "./site/serve.ts";
import { checkPagesSizeV1 } from "./site/pages-size.ts";
import { admitCandidateComponents, watchCandidateNoteRequestsV1 } from "./candidate-components.ts";
import { mobileCandidateCasesV1, mobileCandidateLimitV1 } from "./mobile-candidate.ts";
import { capturedCaseFailureV1, matchesEvaluatedScalarV1, writeRunnableProofV1, type CandidateProofBindingV1 } from "./runnable-proof.ts";

const repository = resolve(import.meta.dir, "../../../../../../..");
const flags = new Map<string, string>(process.argv.slice(2).filter((entry) => entry.startsWith("--")).map((entry) => {
  const at = entry.indexOf("=");
  return at < 0 ? [entry.slice(2), ""] : [entry.slice(2, at), entry.slice(at + 1)];
}));
const browserChannel = flags.get("browser-channel") || undefined;
const address = process.argv.slice(2).find((entry) => !entry.startsWith("--"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(repository, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = (await import(join(repository, "node_modules/playwright/index.mjs"))) as typeof import("playwright");
const { expect: baseExpect } = (await import(join(repository, "node_modules/@playwright/test/index.mjs"))) as typeof import("@playwright/test");
const expect = baseExpect.configure({ timeout: 30_000 });
const output = join(import.meta.dir, "🗑️generated", "acceptance");
const flow = join(repository, "✏️s/🔌️plugins/🌊️flow");

type Language = "en" | "de";
type Names = Record<string, { name: Record<Language, string>; channels: Record<string, Record<Language, string>> }>;
type Widget = { id: string; kind: string; neuronKind?: string };
type Snapshot = { widgets: Widget[]; synapses: { from: string; to: string; toPort: string }[] };
type QuantityNode = keyof typeof fixture.quantity.operators;
type ExchangeNode = { id: { value: string }; position: { x: number; y: number } };
type GraphExchange = { graph: { nodes: ExchangeNode[]; edges: unknown[] } };

const operators: Names = {};
for (const extension of ["🧠️logic", "🧮️math", "📃️list", "📝️text", "🖍️draw", "📐️brep", "🔤️primitive", "🏗️bim", "📖️dictionary"]) Object.assign(operators, JSON.parse(await readFile(join(flow, "🧩️extensions", extension, "🌐️translations/🔣️.json"), "utf8")));

/** 🔤️ The texts the app itself shows in one language, read from the sources that publish them. */
function texts(language: Language) {
  const graph = (language === "de" ? contentHostsDe : contentHostsEn).nodeGraph;
  const de = language === "de";
  return {
    language,
    ui: (key: keyof typeof graph) => (graph[key] as { label: { normal: string } }).label.normal,
    state: (key: "queued" | "computing" | "error" | "skipped") => (graph.state as Record<string, { label: { normal: string } }>)[key]!.label.normal,
    channel: (operator: string, channel: string) => operators[operator]!.channels[channel]![language],
    labels: fixture.locales[de ? "de-DE" : "en-US"],
    preview: fixture.preview.labels[de ? "de-DE" : "en-US"],
    previewLater: de ? "Weiter" : "Later",
    exportGraph: de ? "Graph exportieren" : "Export Graph",
    importGraph: de ? "Graph importieren" : "Import Graph",
    slider: de ? "Schieberegler" : "Slider",
    searchNodes: graphEmptyLabels.search[language],
    each: de ? "Je Element" : "Each item",
    once: de ? "Einmal" : "Once",
    filter: de ? "Filtern" : "Filter",
    fold: de ? "Zusammenfassen" : "Fold",
    repeat: de ? "Wiederholen" : "Repeat",
    rounds: de ? "Anzahl oder Rundengrenze" : "Times or round limit",
    nameOfInput: (name: string) => (de ? `Name von Eingang ${name}` : `Name of input ${name}`),
    removeInput: (name: string) => (de ? `Eingang ${name} entfernen` : `Remove input ${name}`),
    load: de ? "Artefakte laden" : "Load artifacts",
    newKind: (kind: string) => (de ? `Neues Artefakt der Art ${kind}` : `New artifact of kind ${kind}`),
    run: de ? "Ausführen" : "Run",
    live: de ? "Sofort anwenden" : "Apply live",
    renameNote: de ? "Notiz umbenennen" : "Rename note",
    title: de ? "Titel" : "Title",
    localFiles: de ? "Dateien auf diesem Gerät" : "Files on this device",
  };
}
type Texts = ReturnType<typeof texts>;

const flowBrowserContextOptions = (language: Language) => ({ locale: language === "de" ? "de-DE" : "en-US", viewport: { width: 1600, height: 1000 }, acceptDownloads: true, permissions: ["clipboard-read", "clipboard-write"] });

const escaped = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
const template = (text: string) => new RegExp(`^${escaped(text).replace("\\{\\{name\\}\\}", ".*")}`);
const numbers = (rows: readonly string[]) => rows.flatMap((row) => row.replace(/(\d),(\d)/g, "$1.$2").match(/-?\d+(\.\d+)?/g) ?? []).map(Number);
const previewNodeTarget = (id: string) => `${fixture.preview.nodeTargetPrefix}${id}`;

/** 🕹️ One Flow window, driven the way a person drives it. */
class Flow {
  readonly graph: Locator;
  constructor(readonly page: Page, readonly text: Texts, readonly inputMode: "keyboard" | "touch" = "keyboard") {
    this.graph = page.locator(`[data-surface-id="${fixture.surface}"][data-host-snapshot-json]`);
  }
  async open(origin: URL, waitForWidgets = true): Promise<void> {
    await this.page.goto(origin.href, { waitUntil: "domcontentloaded", timeout: 90_000 });
    await expect(this.graph).toBeVisible({ timeout: 90_000 });
    if (waitForWidgets) await expect.poll(async () => (await this.snapshot()).widgets.length).toBeGreaterThan(0);
  }
  async snapshot(): Promise<Snapshot> {
    return JSON.parse((await this.graph.getAttribute("data-host-snapshot-json"))!) as Snapshot;
  }
  node(id: string): Locator {
    return this.graph.locator(`[data-graph-outline-node="${id}"] > button`).first();
  }
  async added(before: Snapshot): Promise<Widget[]> {
    const known = new Set(before.widgets.map((widget) => widget.id));
    return (await this.snapshot()).widgets.filter((widget) => !known.has(widget.id));
  }
  /** 🔎️ Inserts through the canvas search: an operator by its id, the number slider by its name. */
  async insert(query: string): Promise<string> {
    const before = await this.snapshot();
    if (this.inputMode === "touch") {
      const search = before.widgets.length ? this.graph.getByTestId("flow-touch-search")
        : this.graph.getByRole("button", { name: this.text.searchNodes, exact: true });
      await search.tap();
    } else {
      await this.graph.focus();
      await this.graph.press("f");
    }
    const slider = query === "slider";
    await this.graph.getByRole("textbox").fill(slider ? this.text.slider : query);
    const options = this.graph.getByRole("option");
    const option = (slider ? options.filter({ hasText: /Slider|Schieberegler/ }) : options.filter({ has: this.page.getByText(query, { exact: true }) })).first();
    if (this.inputMode === "touch") await option.tap();
    else await option.click();
    await expect.poll(async () => (await this.added(before)).length).toBe(1);
    return (await this.added(before))[0]!.id;
  }
  async focus(id: string): Promise<void> {
    await this.node(id).press("Enter");
    await expect(this.graph).toHaveAttribute("data-diagram-focused-node", id);
    await this.graph.focus();
  }
  async select(ids: readonly string[]): Promise<void> {
    await this.graph.press("Escape");
    for (const [index, id] of ids.entries()) {
      await this.focus(id);
      await this.graph.press(index === 0 ? " " : "Shift+Enter");
    }
  }
  async connect(from: string, fromPort: string, to: string, toPort: string): Promise<void> {
    const wires = async () => (await this.snapshot()).synapses.filter((wire) => wire.from === from && wire.to === to).length;
    const before = await wires();
    await this.graph.getByRole("button", { name: this.text.ui("connectPorts"), exact: true }).press("Enter");
    const choose = (name: string, value: string) => this.graph.getByRole("combobox", { name, exact: true }).selectOption(value);
    await choose(this.text.ui("sourceNode"), from);
    await choose(this.text.ui("sourcePort"), fromPort);
    await choose(this.text.ui("targetNode"), to);
    await choose(this.text.ui("targetPort"), toPort);
    await this.graph.getByRole("button", { name: this.text.ui("connect"), exact: true }).press("Enter");
    await expect.poll(wires).toBeGreaterThan(before);
  }
  private async zoom(): Promise<number> {
    return this.graph.evaluate((host) => {
      const canvas = [...host.querySelectorAll("canvas")].find((entry) => "dagLayoutProbe" in entry) as (HTMLCanvasElement & { dagLayoutProbe: { frame: string } }) | undefined;
      return canvas ? (JSON.parse(canvas.dagLayoutProbe.frame) as { camera: { zoom: number } }).camera.zoom : 0;
    });
  }
  /** 🔭️ Brings a node into view at the Detail level, where rows, values and editors are drawn. */
  async inspect(id: string): Promise<void> {
    await this.focus(id);
    for (let step = 0; step < 24; step++) {
      const zoom = await this.zoom();
      if (zoom >= 1.6) break;
      await this.graph.press("+");
      await expect.poll(() => this.zoom()).toBeGreaterThan(zoom);
    }
    await this.focus(id);
  }
  duplicateButton(id: string): Locator {
    const prefix = `${this.text.ui("duplicate")}: `;
    return this.graph.locator(`[data-graph-outline-node="${id}"]`).getByRole("button", { name: new RegExp(`^${escaped(prefix)}`) });
  }
  /** 🏷️ A node's distinct name, as its outline buttons state it. */
  async name(id: string): Promise<string> {
    const prefix = `${this.text.ui("duplicate")}: `;
    return ((await this.duplicateButton(id).textContent()) ?? "").slice(prefix.length);
  }
  /** 🔢️ The numbers the outline states for a node after its name: what a person set and what the evaluation produced. */
  async values(id: string): Promise<number[]> {
    const stated = (await this.node(id).textContent()) ?? "";
    return numbers(stated.slice((await this.name(id)).length).split(", "));
  }
  async shows(id: string, value: number): Promise<void> {
    await expect.poll(() => this.values(id), { message: `value stated for ${id}` }).toContain(value);
  }
  /** 🎚️ Types a slider's exact value; answers the milliseconds until `watched` shows `expected`. */
  async slide(id: string, value: number, watched?: { id: string; expected: number }): Promise<number> {
    await this.node(id).press("Enter");
    await this.graph.focus();
    await this.graph.press("Enter");
    const entry = this.graph.getByRole("textbox", { name: template(this.text.ui("exactValue")) });
    await entry.fill(String(value));
    await this.page.evaluate(() => addEventListener("keydown", () => ((window as unknown as { typed: number }).typed = performance.now()), { capture: true, once: true }));
    await entry.press("Enter");
    if (!watched) return 0;
    await expect.poll(() => this.values(watched.id), { intervals: [4, 8, 16] }).toContain(watched.expected);
    return this.page.evaluate(() => performance.now() - (window as unknown as { typed: number }).typed);
  }
  /** ✏️ Sets an unwired input in its row. */
  async set(id: string, label: string, value: number | string, measureCommit = false): Promise<void> {
    await this.inspect(id);
    const name = this.text.ui("editInput").replace("{{name}}", label);
    const editor = this.graph.getByRole("button", { name: new RegExp(`^${escaped(name)}(: .*)?$`) }).first();
    if (this.inputMode === "touch") await editor.tap();
    else await editor.press("Enter");
    const control = this.graph.getByRole("textbox", { name }).or(this.graph.getByRole("spinbutton", { name }));
    await control.fill(String(value));
    if (measureCommit) await this.page.evaluate(mode => {
      const state = window as unknown as { flowFirstVisitCommitMs?: number };
      delete state.flowFirstVisitCommitMs;
      const record = () => { state.flowFirstVisitCommitMs = performance.now(); };
      if (mode === "touch") window.addEventListener("pointerdown", record, { capture: true, once: true });
      else {
        const onKey = (event: KeyboardEvent) => { if (event.key === "Enter") { record(); window.removeEventListener("keydown", onKey, true); } };
        window.addEventListener("keydown", onKey, true);
      }
    }, this.inputMode).catch(() => {});
    if (this.inputMode === "touch") await this.graph.getByRole("form", { name, exact: true }).locator("button[type=submit]").tap();
    else await control.press("Enter");
  }
  /** 🗿️ Presses one row of the selected node in the Inspection panel. */
  async panel(id: string, row: string): Promise<void> {
    await this.select([id]);
    const panel = this.page.locator(`[data-slot="panel"][data-active-tab-id="${fixture.inspection.tab}"][data-panel-visible="true"]`);
    if (!(await panel.isVisible())) await this.page.locator(`[id="${fixture.inspection.tab}"]`).click();
    await panel.getByText(row, { exact: true }).click();
  }
  /** 🖼️ Waits for the drawing or shape preview surface and its mounted canvas. */
  async preview(kind: "drawing" | "geometry"): Promise<Locator> {
    const surface = this.page.getByLabel(this.text.preview[kind], { exact: true }).and(this.page.locator(`[data-surface-id="${fixture.preview.surface}"]`));
    await expect(surface.locator("canvas").first()).toBeVisible();
    return surface;
  }
  /** 🧊️ Reads the selected nodes that have actual instances in the shape preview. */
  async previewedNodes(surface: Locator): Promise<string[]> {
    return surface.evaluate((element) => {
      const instances = JSON.parse(element.getAttribute("data-instances-json") ?? "[]") as { id: string; selected: boolean; meshId: string }[];
      const meshes = JSON.parse(element.getAttribute("data-meshes-json") ?? "[]") as { id: string; data: { positions?: number[]; indices?: number[]; edgePositions?: number[] } }[];
      const geometry = new Set(meshes.filter(({ data }) => (data.edgePositions?.length ?? 0) >= 6 || ((data.positions?.length ?? 0) >= 9 && (data.indices?.length ?? 0) >= 3)).map((mesh) => mesh.id));
      return instances.filter((instance) => instance.selected && geometry.has(instance.meshId)).map((instance) => instance.id.split("@")[0]!);
    });
  }
  async currentWorldDraw(surface: Locator): Promise<boolean> {
    return surface.evaluate((element) => {
      const revision = element.getAttribute("data-world-geometry-revision");
      const instances = JSON.parse(element.getAttribute("data-instances-json") ?? "[]") as { id: string; selected: boolean; meshId: string }[];
      const meshes = JSON.parse(element.getAttribute("data-meshes-json") ?? "[]") as { id: string; data: { positions?: number[]; indices?: number[]; edgePositions?: number[] } }[];
      return [...element.querySelectorAll("canvas")].some((canvas) => {
        const { worldGeometryDrawnIds, worldGeometryRevision } = canvas.dataset;
        if (!revision || worldGeometryRevision !== revision || !worldGeometryDrawnIds) return false;
        let drawn: unknown;
        try { drawn = JSON.parse(worldGeometryDrawnIds); } catch { return false; }
        if (!Array.isArray(drawn)) return false;
        const drawnIds = new Set(drawn);
        return instances.some((instance) => instance.selected && drawnIds.has(instance.id) && meshes.some((entry) => entry.id === instance.meshId && ((entry.data.edgePositions?.length ?? 0) >= 6 || ((entry.data.positions?.length ?? 0) >= 9 && (entry.data.indices?.length ?? 0) >= 3))));
      });
    });
  }
  async command(title: string, command: string): Promise<void> {
    await this.page.keyboard.press("Escape");
    await this.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    await this.page.keyboard.press("ControlOrMeta+p");
    await this.page.locator("[role=dialog] [data-slot=command-input]").first().fill(title);
    await this.page.locator(`[data-command-item-id$="${command}"]`).first().click();
  }
}

/** 🧱️ Two sliders, a range, a mapped multiply and add grouped into a cluster, a sum, a condition and its text. */
async function build(flow: Flow) {
  const a = await flow.insert("slider");
  await flow.slide(a, 4);
  const b = await flow.insert("slider");
  await flow.slide(b, 5);
  const range = await flow.insert("list.range");
  await flow.connect(a, "number", range, "count");
  const multiply = await flow.insert("math.multiply");
  await flow.connect(range, "range", multiply, "a");
  await flow.connect(b, "number", multiply, "b");
  const add = await flow.insert("math.add");
  await flow.connect(multiply, "product", add, "a");
  await flow.set(add, flow.text.channel("math.add", "b"), 1);
  const total = await flow.insert("math.sum");
  await flow.connect(add, "sum", total, "list");
  const before = await flow.snapshot();
  await flow.select([multiply, add]);
  await flow.graph.press("ControlOrMeta+g");
  await expect.poll(async () => (await flow.added(before)).map((widget) => widget.kind)).toContain("cluster");
  const cluster = (await flow.added(before)).find((widget) => widget.kind === "cluster")!.id;
  const condition = await flow.insert("logic.greater");
  await flow.connect(total, "sum", condition, "a");
  await flow.set(condition, flow.text.channel("logic.greater", "b"), 30);
  const choice = await flow.insert("logic.select");
  await flow.connect(condition, "boolean", choice, "condition");
  await flow.connect(total, "sum", choice, "whenTrue");
  await flow.connect(b, "number", choice, "whenFalse");
  const written = await flow.insert("text.fromNumber");
  await flow.connect(choice, "result", written, "number");
  await flow.shows(total, 34);
  await flow.shows(written, 34);
  return { a, b, total, condition, cluster, written };
}

/** 🌳️ Clones the typed definition from a public graph export to exercise a full 50-row page. */
function largePreviewGraph(exchange: GraphExchange, id: string, count: number) {
  const seed = exchange.graph.nodes.find((node) => node.id.value === id);
  if (!seed) throw new Error("The graph export omitted the drawing node");
  const nodes = Array.from({ length: count }, (_, index) => ({
    ...seed,
    id: { value: `preview-${String(index + 1).padStart(3, "0")}` },
    position: { x: (index % 12) * 240, y: Math.floor(index / 12) * 120 },
  }));
  return { ...exchange, graph: { ...exchange.graph, nodes, edges: [] } };
}

/** 🪆️ Groups `operator`, fed by `left` and `right`, into a cluster of its own; answers the cluster, the operator and the two input ports. */
async function cluster(flow: Flow, operator: string, left: [string, string], right: [string, string]) {
  const inner = await flow.insert(operator);
  await flow.connect(left[0], left[1], inner, "a");
  await flow.connect(right[0], right[1], inner, "b");
  const before = await flow.snapshot();
  await flow.select([inner]);
  await flow.graph.press("ControlOrMeta+g");
  await expect.poll(async () => (await flow.added(before)).map((widget) => widget.kind)).toContain("cluster");
  const node = (await flow.added(before)).find((widget) => widget.kind === "cluster")!.id;
  const port = async (source: string) => (await flow.snapshot()).synapses.find((wire) => wire.from === source && wire.to === node)!.toPort;
  return { node, inner, left: await port(left[0]), right: await port(right[0]) };
}

/** 🚪️ Runs `edit` inside the cluster `node`. */
async function inside(flow: Flow, node: string, edit: () => Promise<void>): Promise<void> {
  const path = flow.graph.getByRole("navigation", { name: flow.text.ui("clusterPath") });
  await flow.graph.locator(`[data-graph-outline-node="${node}"]`).getByRole("button", { name: new RegExp(`^${escaped(flow.text.ui("openCluster"))}: `) }).press("Enter");
  await expect(path).toBeVisible();
  await edit();
  await path.getByRole("button", { name: flow.text.ui("clusterRoot"), exact: true }).press("Enter");
  await expect(path).toHaveCount(0);
}

/** 🧮️ A filter that keeps the numbers over a slider's value and a fold that sums them, each built in a cluster. */
async function loops(flow: Flow) {
  const count = await flow.insert("slider");
  await flow.slide(count, 10);
  const limit = await flow.insert("slider");
  await flow.slide(limit, 6);
  const range = await flow.insert("list.range");
  await flow.connect(count, "number", range, "count");

  const filter = await cluster(flow, "logic.greater", [range, "range"], [limit, "number"]);
  await flow.panel(filter.node, flow.text.filter);
  await flow.connect(range, "range", filter.node, "items");
  await flow.select([filter.node]);
  const name = flow.page.getByRole("textbox", { name: flow.text.nameOfInput(filter.right), exact: true });
  await name.fill("limit");
  await name.press("Tab");
  await expect(flow.page.getByRole("textbox", { name: flow.text.nameOfInput("limit"), exact: true })).toHaveValue("limit");
  expect((await flow.snapshot()).synapses.some((wire) => wire.from === limit && wire.to === filter.node && wire.toPort === filter.right), "a rename keeps the wire").toBe(true);
  await inside(flow, filter.node, async () => {
    await flow.connect("__in_item", "item", filter.inner, "a");
    await flow.connect(filter.inner, "boolean", "__out_keep", "keep");
  });
  await flow.panel(filter.node, flow.text.removeInput(filter.left));
  const kept = await flow.insert("math.sum");
  await flow.connect(filter.node, "kept", kept, "list");
  await flow.shows(kept, 24);
  await flow.slide(limit, 4);
  await flow.shows(kept, 35);

  const fold = await cluster(flow, "math.add", [range, "range"], [limit, "number"]);
  await flow.panel(fold.node, flow.text.fold);
  await flow.connect(range, "range", fold.node, "items");
  await inside(flow, fold.node, async () => {
    await flow.connect("__in_state", "state", fold.inner, "a");
    await flow.connect("__in_item", "item", fold.inner, "b");
    await flow.connect(fold.inner, "sum", "__out_state", "state");
  });
  const summed = await flow.insert("text.fromNumber");
  await flow.connect(fold.node, "state", summed, "number");
  await flow.shows(summed, 45);
  await flow.slide(count, 5);
  await flow.shows(summed, 10);
}

type Case = (flow: Flow, origin: URL, note: (key: string, value: unknown) => void, release?: string) => Promise<void>;

/** 🔌️ Switches the disposable browser profile's network and waits for the page to observe it. */
async function setFlowNetwork(page: Page, online: boolean): Promise<void> {
  await page.context().setOffline(!online);
  await expect.poll(() => page.evaluate(() => navigator.onLine)).toBe(online);
}

/** ⏱️ Measures opening through the first editable graph and the browser-reported same-origin transfer. */
async function openingMetrics(page: Page) {
  return page.evaluate(() => {
    const navigation = performance.getEntriesByType("navigation")[0] as PerformanceNavigationTiming | undefined;
    const resources = (performance.getEntriesByType("resource") as PerformanceResourceTiming[])
      .filter(entry => new URL(entry.name).origin === location.origin);
    return {
      navigationToGraphReadyMs: Math.round(performance.now()),
      responseStartMs: navigation ? Math.round(navigation.responseStart) : undefined,
      transferBytes: (navigation?.transferSize ?? 0) + resources.reduce((sum, entry) => sum + entry.transferSize, 0),
      sameOriginRequests: resources.length + (navigation ? 1 : 0),
    };
  });
}

/** 🛬️ Resolves the entry URL for a case before its fresh profile loads. */
function acceptanceEntry(origin: URL, id: string): URL {
  if (id !== fixture.firstVisit.case) return origin;
  const entry = new URL(origin);
  entry.searchParams.delete("example");
  return entry;
}

async function expectCopiedFlow(flow: Flow, nodes: readonly string[], edgeCount: number) {
  await expect.poll(() => flow.page.evaluate(async ({ expected, edgeCount }) => {
    try {
      const content = JSON.parse(await navigator.clipboard.readText()) as { schema?: string; nodes?: { id: string }[]; edges?: unknown[] };
      if (content.schema !== "s.flow.clipboard" || !Array.isArray(content.nodes) || !Array.isArray(content.edges)) return false;
      const ids = content.nodes.map(({ id }) => id).sort();
      return content.edges.length === edgeCount && ids.length === expected.length && ids.every((id, index) => id === expected[index]);
    } catch {
      return false;
    }
  }, { expected: [...nodes].sort(), edgeCount }), { message: "one complete copied Flow fragment was published" }).toBe(true);
}

const cases: Record<string, Case> = {
  async [fixture.firstVisit.case](flow, _origin, note) {
    const { operator, input, output, value } = fixture.firstVisit;
    const number = await flow.insert(operator);
    await flow.set(number, flow.text.channel(operator, input), value, true);
    const port = flow.text.channel(operator, output);
    await expect.poll(async () => matchesEvaluatedScalarV1(await flow.node(number).textContent() ?? "", flow.text.ui("result"), port, value), { message: "edited primitive has an evaluated output" }).toBe(true);
    const elapsed = await flow.page.evaluate(() => {
      const started = (window as unknown as { flowFirstVisitCommitMs?: number }).flowFirstVisitCommitMs;
      return started === undefined ? null : performance.now() - started;
    }).catch(() => null);
    note("firstVisitInputToValueMs", elapsed);
    if (elapsed === null) note("firstVisitTimingUnavailable", "input commit timing was not observed");
    note("evaluatedOutput", { operator, output, value });
  },
  async "warm-open"(flow, origin, note) {
    await flow.open(origin);
    note("warmOpening", await openingMetrics(flow.page));
  },
  async "wall-quantity-through-extensions"(flow) {
    const quantity = fixture.quantity;
    const definitions = quantity.operators;
    const widgets = {
      number: await flow.insert(definitions.number),
      wall: await flow.insert(definitions.wall),
      measure: await flow.insert(definitions.measure),
      store: await flow.insert(definitions.store),
      read: await flow.insert(definitions.read),
    };
    const numberLabel = flow.text.channel(definitions.number, "value");
    await flow.set(widgets.number, numberLabel, quantity.initialLength);
    await flow.set(widgets.store, flow.text.channel(definitions.store, "key"), quantity.key);
    await flow.set(widgets.read, flow.text.channel(definitions.read, "key"), quantity.key);
    for (const { from, output, to, input } of quantity.connections) {
      await flow.connect(widgets[from as QuantityNode], output, widgets[to as QuantityNode], input);
    }
    await flow.shows(widgets.read, quantity.initialLength);
    await flow.set(widgets.number, numberLabel, quantity.editedLength);
    await flow.shows(widgets.read, quantity.editedLength);
  },
  async "drawing-and-shape-preview"(flow) {
    const drawing = await flow.insert(fixture.preview.drawing);
    await flow.select([drawing]);
    await flow.preview("drawing");
    const geometry = await flow.insert(fixture.preview.geometry);
    await flow.select([drawing, geometry]);
    const mixed = await flow.preview("geometry");
    await expect.poll(() => flow.previewedNodes(mixed)).toEqual(expect.arrayContaining([drawing, geometry]));
    await expect.poll(() => flow.currentWorldDraw(mixed)).toBe(true);
    const mixedOutline = mixed.getByRole("listbox", { name: flow.text.preview.outline, exact: true });
    const mixedRows = mixedOutline.getByRole("option");
    await expect(mixedRows).toHaveCount(2);
    await mixedOutline.press("End");
    await expect(mixedOutline).toHaveAttribute("aria-activedescendant", (await mixedRows.last().getAttribute("id"))!);
    await mixedOutline.press("Escape");
    await expect(mixed).toBeFocused();
    const drawingOption = mixedOutline.locator(`[data-outline-target=${JSON.stringify(previewNodeTarget(drawing))}]`);
    const drawingOptionId = (await drawingOption.getAttribute("id"))!;
    await mixedOutline.press("Home");
    if (await mixedOutline.getAttribute("aria-activedescendant") !== drawingOptionId) await mixedOutline.press("ArrowDown");
    await expect(mixedOutline).toHaveAttribute("aria-activedescendant", drawingOptionId);
    await mixedOutline.press("Enter");
    const drawingSurface = await flow.preview("drawing");
    await expect(drawingSurface).toBeFocused();
    const outline = drawingSurface.getByRole("listbox", { name: flow.text.preview.outline, exact: true });
    await expect(outline.getByRole("option", { selected: true })).toHaveCount(1);
    await outline.press("Space");
    const allGeometry = await flow.preview("geometry");
    await expect.poll(() => allGeometry.evaluate((surface) => surface.contains(document.activeElement))).toBe(true);
  },
  async "large-preview-outline"(flow) {
    await flow.command(newDocument.label[flow.text.language], newDocument.commandId);
    await expect.poll(async () => (await flow.snapshot()).widgets.length).toBe(0);
    const seed = await flow.insert(fixture.preview.drawing);
    const download = flow.page.waitForEvent("download", { timeout: 30_000 });
    await flow.command(flow.text.exportGraph, "exportGraph");
    await flow.page.locator('[id$=".exportGraph-execute"]').click();
    const exported = JSON.parse(await readFile(await (await download).path(), "utf8")) as GraphExchange;
    expect(exported.graph.edges).toEqual([]);
    const graph = largePreviewGraph(exported, seed, 151);
    const chooser = flow.page.waitForEvent("filechooser", { timeout: 20_000 });
    await flow.command(flow.text.importGraph, "importGraphRequest");
    await (await chooser).setFiles({ name: "large-preview.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(graph)) });
    await expect.poll(async () => (await flow.snapshot()).widgets.length).toBe(graph.graph.nodes.length);
    await flow.select([]);
    const scene = await flow.preview("drawing");
    const outline = scene.getByRole("listbox", { name: flow.text.preview.outline, exact: true });
    const rows = outline.getByRole("option");
    const selected = outline.getByRole("option", { selected: true });
    await expect(rows).toHaveCount(100);
    await expect(rows.first()).toHaveAttribute("aria-setsize", "151");
    await expect(rows.first()).toHaveAttribute("aria-posinset", "1");
    await expect(selected).toHaveCount(0);
    await outline.press("PageDown");
    await expect(rows.first()).toHaveAttribute("aria-posinset", "51");
    await expect(outline).toBeFocused();
    await expect(selected).toHaveCount(0);
    await scene.getByRole("button", { name: flow.text.previewLater, exact: true }).click();
    await expect(rows.first()).toHaveAttribute("aria-posinset", "52");
    await expect(rows.last()).toHaveAttribute("aria-posinset", "151");
    await expect(selected).toHaveCount(0);
    await outline.press("PageUp");
    await expect(rows.first()).toHaveAttribute("aria-posinset", "2");
    await outline.press("PageUp");
    await expect(rows.first()).toHaveAttribute("aria-posinset", "1");
  },
  a: async (flow) => {
    const program = await build(flow);
    const ids = (await flow.snapshot()).widgets.map((widget) => widget.id);
    const names = await Promise.all(ids.map((id) => flow.name(id)));
    expect(new Set(names).size, `distinct node names: ${names.join(" | ")}`).toBe(ids.length);
    const unchanged = async () => {
      await flow.shows(program.total, 34);
      await flow.shows(program.written, 34);
      await expect(flow.node(program.cluster)).not.toContainText(flow.text.state("error"));
    };
    for (const mode of [flow.text.each, flow.text.once, flow.text.repeat]) {
      await flow.panel(program.cluster, mode);
      await unchanged();
    }
    const rounds = flow.page.getByRole("textbox", { name: flow.text.rounds, exact: true });
    await rounds.fill("3");
    await rounds.press("Tab");
    await expect(rounds).toHaveValue("3");
    await unchanged();
    for (const mode of [flow.text.filter, flow.text.fold]) {
      await flow.panel(program.cluster, mode);
      await expect(flow.node(program.cluster)).not.toContainText(flow.text.state("error"));
      await flow.panel(program.cluster, flow.text.once);
      await unchanged();
    }
    await loops(flow);
  },
  b: async (flow, _, note) => {
    const program = await build(flow);
    note("inputToValueMs", await flow.slide(program.a, 6, { id: program.total, expected: 81 }));
    await flow.shows(program.written, 81);
    await expect(flow.graph.locator("[data-graph-announcement]")).toContainText("81");
  },
  c: async (flow) => {
    const program = await build(flow);
    await flow.slide(program.a, 1);
    const check = await flow.insert("logic.assert");
    await flow.connect(program.total, "sum", check, "value");
    await flow.connect(program.condition, "boolean", check, "condition");
    await expect(flow.node(check)).toContainText(flow.text.state("error"));
    const problems = flow.graph.getByRole("list", { name: flow.text.ui("problems") });
    await expect(problems.getByRole("button")).toHaveCount(1);
    await problems.getByRole("button").press("Enter");
    await expect(flow.graph).toHaveAttribute("data-diagram-focused-node", check);
    await flow.slide(program.a, 4);
    await expect(problems).toHaveCount(0);
    await expect(flow.node(check)).not.toContainText(flow.text.state("error"));
  },
  d: async (flow, origin, note) => {
    const name = `Flow note ${Date.now()}`;
    const kind = "s.note.note";
    const create = await flow.insert("artifact.create");
    await flow.panel(create, flow.text.load);
    await flow.panel(create, flow.text.newKind(kind)).catch(() => {
      throw new Error(`no "${flow.text.newKind(kind)}" row on an empty profile: the chooser must offer every kind the catalog can create`);
    });
    await flow.select([create]);
    await flow.page.getByRole("textbox", { name: "Name", exact: true }).fill(name);
    await flow.page.keyboard.press("Enter");
    await flow.panel(create, flow.text.renameNote);
    await flow.set(create, flow.text.title, "1");
    await flow.panel(create, flow.text.run);
    const artifact = `${name} · ${kind}`;
    const read = await flow.insert("artifact.read");
    await flow.panel(read, flow.text.load);
    await flow.panel(read, artifact);
    await flow.inspect(read);
    const update = await flow.insert("artifact.update");
    await flow.panel(update, flow.text.load);
    await flow.panel(update, artifact);
    await flow.panel(update, flow.text.renameNote);
    const source = await flow.insert("slider");
    await flow.slide(source, 2);
    const written = await flow.insert("text.fromNumber");
    await flow.connect(source, "number", written, "number");
    await flow.connect(written, "text", update, "newTitle");
    await flow.panel(update, flow.text.live);
    await flow.shows(read, 2);
    for (const value of [7, 8]) {
      await flow.slide(source, value);
      await flow.shows(read, value);
    }
    const kept = () => flow.page.getByRole("region", { name: flow.text.localFiles }).getByRole("button", { name, exact: true });
    const events = async () => {
      await expect(kept()).toHaveCount(1);
      await kept().click();
      await expect(kept()).toHaveAttribute("aria-current", "true");
      const history = JSON.parse((await flow.page.locator("[data-history-json]").first().getAttribute("data-history-json"))!) as { entries: number; labels: string[] };
      note("noteHistory", history);
      return history.entries;
    };
    expect(await events(), "one event for the create and one per change").toBe(4);
    await flow.open(origin);
    expect(await events(), "nothing written twice after a reload").toBe(4);
  },
  e: async (flow) => {
    const program = await build(flow);
    const path = flow.graph.getByRole("navigation", { name: flow.text.ui("clusterPath") });
    const enter = async () => {
      await flow.graph.locator(`[data-graph-outline-node="${program.cluster}"]`).getByRole("button", { name: new RegExp(`^${escaped(flow.text.ui("openCluster"))}: `) }).press("Enter");
      await expect(path).toBeVisible();
    };
    const leave = async () => {
      await path.getByRole("button", { name: flow.text.ui("clusterRoot"), exact: true }).press("Enter");
      await expect(path).toHaveCount(0);
    };
    await enter();
    const inner = (await flow.graph.locator("[data-graph-outline-node]").filter({ hasText: operators["math.add"]!.name[flow.text.language] }).getAttribute("data-graph-outline-node"))!;
    await flow.set(inner, flow.text.channel("math.add", "b"), 2);
    await flow.graph.focus();
    await flow.graph.press("Escape");
    await flow.graph.press("Escape");
    await expect(path).toHaveCount(0);
    await flow.shows(program.total, 38);
    await flow.graph.press(fixture.undo);
    await flow.shows(program.total, 34);
    await flow.graph.press(fixture.redo);
    await flow.shows(program.total, 38);
    await enter();
    await flow.graph.press(fixture.undo);
    await leave();
    await flow.shows(program.total, 34);
    await enter();
    await flow.graph.press(fixture.redo);
    await leave();
    await flow.shows(program.total, 38);
  },
  async "duplicate-node"(flow) {
    const { operator, input, output, value } = fixture.firstVisit;
    const original = await flow.insert(operator);
    await flow.set(original, flow.text.channel(operator, input), value);
    const port = flow.text.channel(operator, output);
    const evaluates = async (id: string) => matchesEvaluatedScalarV1(await flow.node(id).textContent() ?? "", flow.text.ui("result"), port, value);
    await expect.poll(() => evaluates(original)).toBe(true);
    const before = await flow.snapshot();
    const ids = (snapshot: Snapshot) => snapshot.widgets.map(({ id }) => id).sort();
    const source = before.widgets.find(({ id }) => id === original)!;
    await flow.duplicateButton(original).press("Enter");
    await expect.poll(async () => (await flow.added(before)).length).toBe(1);
    const copy = (await flow.added(before))[0]!;
    expect(copy.kind).toBe(source.kind);
    expect(copy.neuronKind).toBe(source.neuronKind);
    expect(ids(await flow.snapshot())).toEqual([...ids(before), copy.id].sort());
    await expect.poll(() => evaluates(copy.id)).toBe(true);
    await expect.poll(() => evaluates(original)).toBe(true);
    await flow.graph.focus();
    await flow.graph.press(fixture.undo);
    await expect.poll(async () => ids(await flow.snapshot())).toEqual(ids(before));
    await expect.poll(() => evaluates(original)).toBe(true);
  },
  async "clipboard-subgraph"(flow) {
    const source = await flow.insert("slider");
    const target = await flow.insert("text.fromNumber");
    await flow.connect(source, "number", target, "number");
    const before = await flow.snapshot();
    const modifier = process.platform === "darwin" ? "Meta" : "Control";
    const snapshotIds = (snapshot: Snapshot) => snapshot.widgets.map(({ id }) => id).sort();
    const kinds = (snapshot: Snapshot, id: string) => {
      const widget = snapshot.widgets.find((item) => item.id === id);
      return [widget?.kind, widget?.neuronKind];
    };
    const paste = async () => {
      await flow.graph.press(`${modifier}+v`);
      await expect.poll(async () => (await flow.added(before)).length).toBe(2);
      const pasted = await flow.added(before);
      const ids = new Set(pasted.map(({ id }) => id));
      const after = await flow.snapshot();
      expect(snapshotIds(after)).toEqual([...snapshotIds(before), ...ids].sort());
      const wire = after.synapses.filter(({ from, to }) => ids.has(from) && ids.has(to));
      expect(wire).toHaveLength(1);
      expect(wire[0]!.toPort).toBe("number");
      expect(kinds(after, wire[0]!.from)).toEqual(kinds(before, source));
      expect(kinds(after, wire[0]!.to)).toEqual(kinds(before, target));
      expect(after.synapses).toHaveLength(before.synapses.length + 1);
      expect(after.synapses).toEqual(expect.arrayContaining(before.synapses));
      return [...ids];
    };

    await flow.select([source, target]);
    await flow.graph.press(`${modifier}+c`);
    await expectCopiedFlow(flow, [source, target], 1);
    const firstPaste = await paste();
    await flow.select(firstPaste);
    await flow.graph.press(`${modifier}+x`);
    await expect.poll(async () => snapshotIds(await flow.snapshot())).toEqual(snapshotIds(before));
    const wireKeys = (snapshot: Snapshot) => snapshot.synapses.map((wire) => JSON.stringify(wire)).sort();
    await expect.poll(async () => wireKeys(await flow.snapshot())).toEqual(wireKeys(before));
    await expectCopiedFlow(flow, firstPaste, 1);
    await paste();
  },
  async "delete-connected-node"(flow) {
    const program = await build(flow);
    const before = await flow.snapshot();
    const incident = before.synapses.filter((wire) => wire.from === program.condition || wire.to === program.condition);
    expect(incident.length).toBe(2);
    const canonical = (snapshot: Snapshot) => ({
      widgets: snapshot.widgets.map(({ id, kind }) => id + ":" + kind).sort(),
      synapses: snapshot.synapses.map((wire) => JSON.stringify(wire)).sort(),
    });
    const removed = {
      widgets: before.widgets.filter(({ id }) => id !== program.condition),
      synapses: before.synapses.filter((wire) => wire.from !== program.condition && wire.to !== program.condition),
    };
    await flow.select([program.condition]);
    await flow.command(flow.text.language === "de" ? "Auswahl löschen" : "Delete Selection", "deleteSelection");
    await expect.poll(async () => canonical(await flow.snapshot())).toEqual(canonical(removed));
    await flow.shows(program.written, 5);
    await flow.graph.focus();
    await flow.graph.press(fixture.undo);
    await expect.poll(async () => canonical(await flow.snapshot())).toEqual(canonical(before));
    await flow.shows(program.total, 34);
    await flow.shows(program.written, 34);
    await flow.graph.focus();
    await flow.graph.press(fixture.redo);
    await expect.poll(async () => canonical(await flow.snapshot())).toEqual(canonical(removed));
    await flow.shows(program.written, 5);
  },
  f: async (flow, origin, _, release) => {
    const language = flow.text.language;
    await flow.command(newDocument.label[language], newDocument.commandId);
    await expect.poll(async () => (await flow.snapshot()).widgets.length).toBe(0);
    await build(flow);
    const saved = await flow.snapshot();
    await flow.graph.focus();
    await flow.graph.press("ControlOrMeta+a");
    await flow.graph.press("ControlOrMeta+c");
    await expectCopiedFlow(flow, saved.widgets.map(({ id }) => id), saved.synapses.length);
    const firstVisit = new URL(origin);
    firstVisit.searchParams.delete("example");
    const recipient = await flow.page.context().browser()!.newContext(flowBrowserContextOptions(language));
    try {
      const second = new Flow(await recipient.newPage(), flow.text);
      const requestFailures = watchSiteRequests(second.page, origin, release);
      const errors = watchPageErrors(second.page);
      await second.open(firstVisit, false);
      expect((await second.snapshot()).widgets).toHaveLength(0);
      await second.graph.focus();
      await second.graph.press("ControlOrMeta+v");
      await expect.poll(async () => (await second.snapshot()).widgets.length).toBe(saved.widgets.length);
      const pasted = await second.snapshot();
      expect(pasted.synapses).toHaveLength(saved.synapses.length);
      const total = pasted.widgets.find((widget) => widget.neuronKind === "math.sum")!.id;
      await second.shows(total, 34);
      expect(errors).toEqual([]);
      expect(requestFailures).toEqual([]);
    } finally { await recipient.close(); }
  },
  g: async (flow, origin, _, release) => {
    const language = flow.text.language;
    await flow.command(newDocument.label[language], newDocument.commandId);
    await expect.poll(async () => (await flow.snapshot()).widgets.length).toBe(0);
    const program = await build(flow);
    const saved = await flow.snapshot();
    const download = flow.page.waitForEvent("download", { timeout: 30_000 });
    await flow.command(flow.text.labels.exportDocument, fixture.archive.exportCommand);
    const buffer = await readFile(await (await download).path());
    const browser = flow.page.context().browser()!;
    const firstVisit = new URL(origin);
    firstVisit.searchParams.delete("example");
    const file = `flow${fixture.archive.extension}`;
    const checkArchive = async (imported: Flow, total = 34) => {
      await expect.poll(async () => (await imported.snapshot()).widgets.map(({ id, kind }) => `${id}:${kind}`)).toEqual(saved.widgets.map(({ id, kind }) => `${id}:${kind}`));
      expect((await imported.snapshot()).synapses).toEqual(saved.synapses);
      await imported.shows(program.total, total);
      await imported.shows(program.written, total);
    };
    const reopenArchive = async (imported: Flow) => {
      const { rename, recent } = localDocuments.commands;
      const name = "Transferred Flow";
      const documents = imported.page.getByRole("dialog", { name: localDocuments.texts.title[language], exact: true });
      const kept = documents.getByRole("button", { name: new RegExp(`^${name}(?:\\s|$)`) });
      await imported.command(rename.label[language], rename.id);
      const nameField = documents.getByRole("textbox", { name: localDocuments.texts.newName[language], exact: true });
      await nameField.fill(name);
      await nameField.press("Enter");
      await expect(kept).toBeVisible();
      const documentId = await kept.getAttribute("data-document-open");
      expect(documentId).toBeTruthy();
      await imported.open(firstVisit, false);
      await imported.command(recent.label[language], recent.id);
      await expect(kept).toHaveAttribute("data-document-open", documentId!);
      await kept.press("Enter");
    };
    const opened = flow.text.labels.opened.replace("{file}", file);
    const recipient = await browser.newContext(flowBrowserContextOptions(flow.text.language));
    try {
      const imported = new Flow(await recipient.newPage(), flow.text);
      const requestFailures = watchSiteRequests(imported.page, origin, release);
      const errors = watchPageErrors(imported.page);
      await imported.open(firstVisit, false);
      expect((await imported.snapshot()).widgets).toHaveLength(0);
      const chooser = imported.page.waitForEvent("filechooser", { timeout: 20_000 });
      await imported.command(flow.text.labels.importDocument, fixture.archive.importCommand);
      await (await chooser).setFiles({ name: file, mimeType: "application/octet-stream", buffer });
      await expect(imported.page.getByText(opened, { exact: true })).toBeVisible({ timeout: 60_000 });
      await checkArchive(imported);
      await reopenArchive(imported);
      await checkArchive(imported);
      try {
        for (const edit of fixture.archive.connectionEdits) {
          await setFlowNetwork(imported.page, edit.online);
          await imported.slide(program.b, edit.value);
          await checkArchive(imported, edit.total);
        }
      } finally { await recipient.setOffline(false); }
      expect(errors).toEqual([]);
      expect(requestFailures).toEqual([]);
    } finally { await recipient.close(); }
    const dropRecipient = await browser.newContext(flowBrowserContextOptions(language));
    try {
      const dropped = new Flow(await dropRecipient.newPage(), flow.text);
      const requestFailures = watchSiteRequests(dropped.page, origin, release);
      const errors = watchPageErrors(dropped.page);
      await dropped.open(firstVisit, false);
      expect((await dropped.snapshot()).widgets).toHaveLength(0);
      const accepted = await dropped.page.evaluate(({ name, base64 }) => {
        const bytes = Uint8Array.from(atob(base64), character => character.charCodeAt(0));
        const transfer = new DataTransfer();
        transfer.items.add(new File([bytes], name, { type: "application/octet-stream" }));
        const drag = (kind: string) => !document.body.dispatchEvent(new DragEvent(kind, { bubbles: true, cancelable: true, dataTransfer: transfer }));
        return { over: drag("dragover"), drop: drag("drop") };
      }, { name: file, base64: buffer.toString("base64") });
      expect(accepted).toEqual({ over: true, drop: true });
      await expect(dropped.page.getByText(opened, { exact: true })).toBeVisible({ timeout: 60_000 });
      await checkArchive(dropped);
      await reopenArchive(dropped);
      await checkArchive(dropped);
      expect(errors).toEqual([]);
      expect(requestFailures).toEqual([]);
    } finally { await dropRecipient.close(); }
  },
  h: async (flow, _, note) => {
    const range = await flow.insert("list.range");
    await flow.set(range, flow.text.channel("list.range", "count"), 10);
    const multiply = await flow.insert("math.multiply");
    await flow.connect(range, "range", multiply, "a");
    await flow.set(multiply, flow.text.channel("math.multiply", "b"), 2);
    const total = await flow.insert("math.sum");
    await flow.connect(multiply, "product", total, "list");
    await flow.shows(total, 90);
    await flow.set(range, flow.text.channel("list.range", "count"), 65_000);
    await expect(flow.node(total)).toContainText(new RegExp(`${flow.text.state("computing")}|${flow.text.state("queued")}`), { timeout: 10_000 });
    const bar = (phase: "running" | "cancelled") => flow.graph.locator(`[data-graph-evaluation="${phase}"]`);
    await expect(bar("running")).toBeVisible();
    const started = Date.now();
    await flow.graph.press("Shift+Escape");
    await expect(bar("cancelled")).toBeVisible();
    note("cancelledAfterMs", Date.now() - started);
    await expect(flow.node(total)).toContainText(flow.text.state("skipped"));
    await bar("cancelled").getByRole("button", { name: flow.text.ui("evaluateAgain"), exact: true }).press("Enter");
    await bar("running").getByRole("button", { name: flow.text.ui("cancelEvaluation"), exact: true }).press("Enter");
    await expect(bar("cancelled")).toBeVisible();
    await flow.set(range, flow.text.channel("list.range", "count"), 10);
    await flow.shows(total, 90);
    await expect(flow.graph.locator("[data-graph-evaluation]")).toHaveCount(0);
  },
};

const GAPS: string[] = [];

/** 🌐️ Records failed requests and refused immutable assets of the pinned release. */
function watchSiteRequests(page: Page, origin: URL, release?: string): string[] {
  const failures: string[] = [];
  const immutable = release === undefined ? undefined : new URL("r/" + encodeURIComponent(release) + "/", origin).pathname;
  page.on("response", (response) => {
    const url = new URL(response.url());
    if (url.origin === origin.origin && (response.status() >= 500 || (immutable !== undefined && url.pathname.startsWith(immutable) && response.status() >= 400))) failures.push(`${response.status()} ${url.pathname}`);
  });
  page.on("requestfailed", (request) => {
    const url = new URL(request.url());
    const reason = request.failure()?.errorText;
    if (url.origin === origin.origin && reason && reason !== "net::ERR_ABORTED") failures.push(`${reason} ${url.pathname}`);
  });
  return failures;
}

/** 🧯️ Captures page faults and console errors for every independently opened profile. */
function watchPageErrors(page: Page): string[] {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("console", (message) => void (message.type() === "error" && errors.push(message.text())));
  return errors;
}

async function run(origin: URL, reportRoot = output, release?: string, proofBinding?: CandidateProofBindingV1): Promise<boolean> {
  const only = flags.get("only") ? flags.get("only")!.split(",") : Object.keys(cases);
  const languages = (flags.get("locale") ? flags.get("locale")!.split(",") : ["en", "de"]) as Language[];
  const report: Record<string, unknown>[] = [];
  await mkdir(reportRoot, { recursive: true });
  const args = ["--enable-unsafe-webgpu", "--enable-gpu", ...(process.platform === "darwin" ? ["--use-angle=metal"] : [])];
  const browser = await chromium.launch({ channel: browserChannel, args });
  try {
    for (const language of languages) {
      for (const id of only) {
        const context: BrowserContext = await browser.newContext(flowBrowserContextOptions(language));
        await context.addInitScript(() => performance.setResourceTimingBufferSize(2000));
        const noteRequests = release !== undefined && (id === fixture.firstVisit.case || id === "d") ? watchCandidateNoteRequestsV1(context, origin, release) : undefined;
        const page = await context.newPage();
        const requestFailures = watchSiteRequests(page, origin, release);
        const errors = watchPageErrors(page);
        const entry: Record<string, unknown> = { case: id, language, errors, requestFailures };
        const started = Date.now();
        try {
          const flow = new Flow(page, texts(language));
          await flow.open(acceptanceEntry(origin, id), id !== fixture.firstVisit.case);
          entry.opening = await openingMetrics(page);
          if (noteRequests) entry.noteRequestsAtGraphReady = await noteRequests();
          await cases[id]!(flow, origin, (key, value) => (entry[key] = value), release);
          if (errors.length || requestFailures.length) throw new Error(`the page reported ${errors.length} application error(s) and ${requestFailures.length} site request failure(s)`);
          entry.status = "passed";
        } catch (error) {
          entry.status = "failed";
          entry.error = String(error instanceof Error ? error.message : error).slice(0, 2000);
          entry.accessibility = (await page.locator("body").ariaSnapshot().catch(() => "")).slice(0, 6000);
        }
        entry.ms = Date.now() - started;
        if (noteRequests) entry.noteRequestsAtCaseEnd = await noteRequests();
        entry.screenshot = `${id}-${language}.png`;
        const screenshotPath = join(reportRoot, String(entry.screenshot));
        const screenshotCaptured = await page.screenshot({ path: screenshotPath }).then(() => true, () => false);
        entry.screenshotCaptured = screenshotCaptured;
        const captureFailure = capturedCaseFailureV1(screenshotCaptured, errors, requestFailures);
        if (captureFailure) {
          entry.status = "failed";
          entry.error ??= captureFailure;
        }
        await context.close();
        report.push(entry);
        console.log(`${id} ${language}: ${entry.status}${entry.inputToValueMs === undefined ? "" : `, input to value ${Math.round(entry.inputToValueMs as number)} ms`}${entry.error ? ` — ${String(entry.error).split("\n")[0]}` : ""}`);
        const reportPath = join(reportRoot, "report.json");
        await writeFile(reportPath, JSON.stringify({ origin: origin.href, cases: report, gaps: GAPS }, null, 1));
        const proof = await writeRunnableProofV1({ binding: proofBinding, entry, reportRoot, reportPath, screenshotPath, screenshotCaptured, browserChannel: browserChannel ?? "bundled-chromium" });
        if (proof) console.log(`Runnable proof for release ${release} in ${proof}`);
      }
    }
  } finally {
    await browser.close();
  }
  const failed = report.filter((entry) => entry.status !== "passed").length;
  console.log(`${report.length - failed}/${report.length} passed; report and pictures in ${reportRoot}`);
  return failed === 0;
}


async function diagnoseNoteCandidate(folder: string): Promise<boolean> {
  const { SITE_MANIFEST, readSitePromotionCandidateV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts");
  const candidate = await realpath(folder), manifestPath = join(candidate, SITE_MANIFEST);
  const receiptHash = async () => createHash("sha256").update(await readFile(manifestPath)).digest("hex");
  const receiptSha256 = await receiptHash(), checked = await readSitePromotionCandidateV1(candidate, receiptSha256);
  await mkdir(output, { recursive: true });
  const reportRoot = await mkdtemp(join(output, `note-${checked.release}-`));
  const files = new Map(checked.files.map(({ path, sha256 }) => [path, sha256]));
  const server = await serveFlowSiteV1(candidate, 0, files), casesRun: Record<string, unknown>[] = [];
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  try {
    const descriptors = await admitCandidateComponents(server.origin, checked.release, files);
    browser = await chromium.launch({ channel: browserChannel, args: ["--enable-unsafe-webgpu", "--enable-gpu", ...(process.platform === "darwin" ? ["--use-angle=metal"] : [])] });
    for (const language of ["en", "de"] as const) {
      const context = await browser.newContext(flowBrowserContextOptions(language));
      const page = await context.newPage(), errors = watchPageErrors(page), requestFailures = watchSiteRequests(page, server.origin, checked.release);
      const entry: Record<string, unknown> = { language, errors, requestFailures };
      try {
        await context.grantPermissions(["clipboard-read", "clipboard-write"], { origin: server.origin.origin });
        const flow = new Flow(page, texts(language)), name = `Editor note ${Date.now()}`, text = `Note editor witness ${language}`;
        await flow.open(acceptanceEntry(server.origin, fixture.firstVisit.case), false);
        const create = await flow.insert("artifact.create");
        await flow.panel(create, flow.text.load); await flow.panel(create, flow.text.newKind("s.note.note"));
        await flow.select([create]); await page.getByRole("textbox", { name: "Name", exact: true }).fill(name); await page.keyboard.press("Enter");
        await flow.panel(create, flow.text.renameNote); await flow.set(create, flow.text.title, "1");
        await flow.panel(create, flow.text.run);
        const file = () => page.getByRole("region", { name: flow.text.localFiles }).getByRole("button", { name, exact: true });
        await expect(file()).toHaveAttribute("data-semio-local-persisted", "true");
        await file().click();
        const canvas = () => page.locator("[data-surface-id=\"note.play.composite\"]").first();
        await expect(canvas()).toBeVisible(); await canvas().click(); await canvas().focus();
        await page.evaluate(value => navigator.clipboard.writeText(value), text);
        await page.keyboard.press(process.platform === "darwin" ? "Meta+V" : "Control+V");
        await expect(canvas().getByText(text, { exact: true })).toBeVisible();
        await page.reload({ waitUntil: "domcontentloaded" });
        await expect(file()).toBeVisible({ timeout: 90_000 }); await file().click();
        await expect(canvas()).toBeVisible(); await expect(canvas().getByText(text, { exact: true })).toBeVisible();
        if (errors.length || requestFailures.length) throw new Error("candidate reported page or request failures");
        entry.status = "passed";
      } catch (error) { entry.status = "failed"; entry.error = String(error); }
      entry.screenshot = `${language}.png`;
      const captured = await page.screenshot({ path: join(reportRoot, String(entry.screenshot)) }).then(() => true, () => false);
      if (capturedCaseFailureV1(captured, errors, requestFailures)) entry.status = "failed";
      await context.close(); casesRun.push(entry);
    }
    const unchanged = await receiptHash() === receiptSha256;
    const passed = unchanged && casesRun.length === 2 && casesRun.every(row => row.status === "passed");
    const reportPath = join(reportRoot, "note-diagnostic.json");
    await writeFile(reportPath + ".new", JSON.stringify({ kind: "note-editor-diagnostic", candidate, release: checked.release, receiptSha256, receiptUnchanged: unchanged, descriptors, cases: casesRun, passed, limitation: "Reload closes the editor session; this does not exercise a close button." }, null, 2) + "\n");
    await rename(reportPath + ".new", reportPath);
    console.log(`Note diagnostic ${passed ? "passed" : "failed"}: ${reportPath}`);
    return passed;
  } finally { await browser?.close(); await server.close(); }
}

/** 📱️ Exercises first visit and populated-graph touch insertion against a receipt-verified candidate. */
async function diagnoseMobileCandidate(folder: string): Promise<boolean> {
  const { SITE_MANIFEST, readSitePromotionCandidateV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts");
  const candidate = await realpath(folder), manifestPath = join(candidate, SITE_MANIFEST);
  const receiptHash = async () => createHash("sha256").update(await readFile(manifestPath)).digest("hex");
  const receiptSha256 = await receiptHash(), checked = await readSitePromotionCandidateV1(candidate, receiptSha256);
  await mkdir(output, { recursive: true });
  const reportRoot = await mkdtemp(join(output, `mobile-${checked.release}-`));
  const reportPath = join(reportRoot, "mobile-diagnostic.json"), casesRun: Record<string, unknown>[] = [];
  const files = new Map(checked.files.map(({ path, sha256 }) => [path, sha256]));
  const server = await serveFlowSiteV1(candidate, 0, files);
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  try {
    const componentDescriptors = await admitCandidateComponents(server.origin, checked.release, files);
    browser = await chromium.launch({ channel: browserChannel, args: ["--enable-unsafe-webgpu", "--enable-gpu", ...(process.platform === "darwin" ? ["--use-angle=metal"] : [])] });
    for (const profile of mobileCandidateCasesV1()) {
      const language = profile.language as Language;
      const context = await browser.newContext({ ...flowBrowserContextOptions(language), viewport: { width: profile.width, height: profile.height }, hasTouch: true, isMobile: true });
      const page = await context.newPage(), errors = watchPageErrors(page), requestFailures = watchSiteRequests(page, server.origin, checked.release);
      const entry: Record<string, unknown> = { profile: profile.id, viewport: { width: profile.width, height: profile.height }, language, hasTouch: true, interaction: "touch-with-keyboard-zoom", errors, requestFailures };
      try {
        const flow = new Flow(page, texts(language), "touch");
        await flow.open(acceptanceEntry(server.origin, fixture.firstVisit.case), false);
        entry.opening = await openingMetrics(page);
        await cases[fixture.firstVisit.case]!(flow, server.origin, (key, value) => (entry[key] = value), checked.release);
        entry.touchPopulatedInsertion = await flow.insert(fixture.firstVisit.operator);
        if (errors.length || requestFailures.length) throw new Error(`the page reported ${errors.length} application error(s) and ${requestFailures.length} site request failure(s)`);
        entry.status = "passed";
      } catch (error) {
        entry.status = "failed";
        entry.error = String(error instanceof Error ? error.message : error).slice(0, 2000);
      }
      entry.screenshot = `${profile.id}-${language}.png`;
      const screenshotCaptured = await page.screenshot({ path: join(reportRoot, String(entry.screenshot)) }).then(() => true, () => false);
      entry.screenshotCaptured = screenshotCaptured;
      const captureFailure = capturedCaseFailureV1(screenshotCaptured, errors, requestFailures);
      if (captureFailure) {
        entry.status = "failed";
        entry.error ??= captureFailure;
      }
      await context.close();
      casesRun.push(entry);
      const report = { kind: "mobile-diagnostic", candidate, release: checked.release, receiptSha256, componentDescriptors, browserChannel: browserChannel ?? "bundled-chromium", limitations: mobileCandidateLimitV1, cases: casesRun, completed: false };
      await writeFile(reportPath + ".new", JSON.stringify(report, null, 2) + "\n");
      await rename(reportPath + ".new", reportPath);
    }
    const unchanged = await receiptHash() === receiptSha256;
    const passed = unchanged && casesRun.length === mobileCandidateCasesV1().length && casesRun.every(entry => entry.status === "passed");
    const report = { kind: "mobile-diagnostic", candidate, release: checked.release, receiptSha256, receiptUnchanged: unchanged, componentDescriptors, browserChannel: browserChannel ?? "bundled-chromium", limitations: mobileCandidateLimitV1, cases: casesRun, completed: true, passed, completedAt: new Date().toISOString() };
    await writeFile(reportPath + ".new", JSON.stringify(report, null, 2) + "\n");
    await rename(reportPath + ".new", reportPath);
    console.log(`Mobile diagnostic ${passed ? "passed" : "failed"}: ${reportPath}`);
    return passed;
  } finally {
    await browser?.close();
    await server.close();
    await rm(reportPath + ".new", { force: true });
  }
}

/** 📌️ Binds a complete bilingual run to the exact publication checked by the browser. */
async function acceptCandidate(folder: string): Promise<boolean> {
  const { SITE_MANIFEST, readSitePromotionCandidateV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts");
  const candidate = await realpath(folder);
  const receiptPath = join(candidate, SITE_MANIFEST);
  const receiptHash = async () => createHash("sha256").update(await readFile(receiptPath)).digest("hex");
  const receiptSha256 = await receiptHash();
  const checked = await readSitePromotionCandidateV1(candidate, receiptSha256);
  const pagesSize = checkPagesSizeV1(checked.files, (await readFile(receiptPath)).byteLength);
  console.log("GitHub Pages candidate size:", JSON.stringify(pagesSize));
  if (!pagesSize.ok) throw new Error("Candidate exceeds GitHub Pages or Git size limits");
  await mkdir(output, { recursive: true });
  const reportRoot = await mkdtemp(join(output, `release-${checked.release}-`));
  const acceptedFile = join(reportRoot, "accepted-candidate.json");
  const temporary = `${acceptedFile}.new`;
  const files = new Map(checked.files.map(({ path, sha256 }) => [path, sha256]));
  const server = await serveFlowSiteV1(candidate, 0, files);
  try {
    const componentDescriptors = await admitCandidateComponents(server.origin, checked.release, files);
    server.origin.searchParams.set("example", "demo");
    const proofBinding = { candidate, release: checked.release, manifestPath: receiptPath, receiptSha256 };
    if (!await run(server.origin, reportRoot, checked.release, proofBinding)) return false;
    if (await receiptHash() !== receiptSha256) throw new Error("The publication receipt changed during browser acceptance");
    await writeFile(temporary, JSON.stringify({ candidate, release: checked.release, receiptSha256, languages: ["en", "de"], componentDescriptors, cases: Object.keys(cases) }, null, 2) + "\n");
    await rename(temporary, acceptedFile);
    console.log(`Accepted release ${checked.release} with receipt ${receiptSha256} in ${acceptedFile}`);
    return true;
  } finally {
    await server.close();
    await rm(temporary, { force: true });
  }
}

/** 🧪️ Without a server: every operator, channel, row title and command the script names exists in the source, and the
 * helpers read a stand-in page shaped like the outline and the file list. */
async function dryRun(): Promise<boolean> {
  const failures: string[] = [];
  for (const operator of [fixture.preview.drawing, fixture.preview.geometry, ...Object.values(fixture.quantity.operators)]) if (!operators[operator]) failures.push(`operator ${operator}`);
  for (const { from, output, to, input } of fixture.quantity.connections) {
    for (const [node, port] of [[from, output], [to, input]] as const) {
      if (!operators[fixture.quantity.operators[node as QuantityNode]]?.channels[port]) failures.push(`quantity port ${node}.${port}`);
    }
  }
  const previewRoot = join(flow, "🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview");
  const previewSources = (await Promise.all(["🦀️.rs", "🌳️outline/🦀️.rs"].map((path) => readFile(join(previewRoot, path), "utf8")))).join("\n");
  for (const label of [fixture.preview.surface, ...Object.values(fixture.preview.labels).flatMap(Object.values)]) {
    if (!previewSources.includes(JSON.stringify(label))) failures.push(`preview label ${label}`);
  }
  const assembly = await readFile(join(previewRoot, "../../../../🚀️app-assembly/🦀️.rs"), "utf8");
  const vocabulary = await readFile(join(previewRoot, "../../../../🧱️editor-vocabulary/🦀️.rs"), "utf8");
  if (!vocabulary.includes(`FLOW_GRAPH_NODE_TARGET_PREFIX: &str = ${JSON.stringify(fixture.preview.nodeTargetPrefix)}`)) failures.push("preview node target prefix");
  for (const language of ["en", "de"] as const) {
    const text = texts(language);
    if (!previewSources.includes(JSON.stringify(text.previewLater))) failures.push(`pager label ${language}`);
    for (const label of [text.exportGraph, text.importGraph]) if (!assembly.includes(JSON.stringify(label))) failures.push(`graph command ${label}`);
  }
  const large = largePreviewGraph({ graph: { nodes: [{ id: { value: "seed" }, position: { x: 0, y: 0 } }], edges: [] } }, "seed", 151);
  expect(new Set(large.graph.nodes.map(({ id }) => id.value)).size).toBe(151);
  const own = await readFile(import.meta.path, "utf8");
  for (const [, operator] of own.matchAll(/insert\("((?:math|list|logic|text)\.\w+)"\)/g)) if (!operators[operator!]) failures.push(`operator ${operator}`);
  for (const [, operator, channel] of own.matchAll(/channel\("([\w.]+)", "(\w+)"\)/g)) if (!operators[operator!]?.channels[channel!]) failures.push(`channel ${operator}.${channel}`);
  for (const language of ["en", "de"] as const) {
    const text = texts(language);
    for (const [, key] of own.matchAll(/text\.ui\("(\w+)"\)/g)) if (typeof text.ui(key as never) !== "string") failures.push(`label ${language} ${key}`);
  }
  const sources = await Promise.all(["🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🔗️artifact-nodes/🎛️controls/🦀️.rs", "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔌️cluster-ports/🦀️.rs", "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🩹️patch-flow-widgets/🦀️.rs", "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/⏳️evaluation/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/♿️outline/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗂️local-catalog/📂️files/🟦️.tsx"].map((path) => readFile(join(repository, path), "utf8")));
  for (const language of ["en", "de"] as const) {
    const text = texts(language);
    for (const row of [text.load, text.run, text.live, text.localFiles, text.each, text.once, text.filter, text.fold, text.repeat, text.rounds, "Name of {english} {name}", "Name von {german} {name}", "Remove {english} {name}", "{german} {name} entfernen", "data-graph-evaluation", "data-graph-announcement", "data-graph-outline-node", text.newKind("").trim()]) if (!sources.join("\n").includes(row)) failures.push(`row ${row}`);
  }
  const browser = await chromium.launch({ channel: browserChannel });
  try {
    const page = await browser.newPage();
    await page.setContent(`<div data-surface-id="${fixture.surface}" data-host-snapshot-json='{"widgets":[{"id":"n","kind":"neuron"}],"synapses":[]}' tabindex="0" role="application">
      <div data-graph-outline><ul><li data-graph-outline-node="n"><button onclick="this.closest('[role=application]').setAttribute('data-diagram-focused-node','n')">Add 2, operator, sum 34.5 (number), ready</button><button>Duplicate: Add 2</button></li></ul></div></div>
      <div data-surface-id="${fixture.preview.surface}" aria-label="${fixture.preview.labels["en-US"].drawing}"><canvas></canvas></div>
      <div data-surface-id="${fixture.preview.surface}" aria-label="${fixture.preview.labels["en-US"].geometry}"
        data-instances-json='[{"id":"drawing@output#0","meshId":"wire","selected":true},{"id":"box@output#0","meshId":"mesh","selected":true},{"id":"other@output#0","meshId":"mesh","selected":false},{"id":"pending@output#0","meshId":"pending","selected":true}]'
        data-meshes-json='[{"id":"wire","data":{"edgePositions":[0,0,0,1,1,0]}},{"id":"mesh","data":{"positions":[0,0,0,1,0,0,0,1,0],"indices":[0,1,2]}},{"id":"pending","data":{}}]'>
        <canvas></canvas><ul role="listbox" aria-label="${fixture.preview.labels["en-US"].outline}">
          <li role="option" data-outline-target="${fixture.preview.nodeTargetPrefix}drawing">Ellipse</li>
          <li role="option" data-outline-target="${fixture.preview.nodeTargetPrefix}box">Box</li>
        </ul></div>`);
    const flow = new Flow(page, texts("en"));
    await flow.shows("n", 34.5);
    await expect(flow.duplicateButton("n")).toHaveCount(1);
    expect((await flow.added({ widgets: [], synapses: [] })).map((widget) => widget.id)).toEqual(["n"]);
    expect(await flow.values("n")).not.toContain(2);
    await flow.preview("drawing");
    const geometry = await flow.preview("geometry");
    expect(await flow.previewedNodes(geometry)).toEqual(["drawing", "box"]);
    await geometry.evaluate((element) => {
      element.setAttribute("data-world-geometry-revision", "new");
      const canvas = element.querySelector("canvas")!;
      Object.assign(canvas.dataset, { worldGeometryRevision: "old", worldGeometryDrawnIds: JSON.stringify(["box@output#0", "other@output#0"]) });
    });
    expect(await flow.currentWorldDraw(geometry)).toBe(false);
    await geometry.locator("canvas").evaluate((canvas: HTMLCanvasElement) => { canvas.dataset.worldGeometryRevision = "new"; });
    expect(await flow.currentWorldDraw(geometry)).toBe(true);
    await geometry.locator("canvas").evaluate((canvas: HTMLCanvasElement) => { canvas.dataset.worldGeometryDrawnIds = JSON.stringify(["other@output#0", "pending@output#0"]); });
    expect(await flow.currentWorldDraw(geometry)).toBe(false);
    await geometry.locator("canvas").evaluate((canvas: HTMLCanvasElement) => { canvas.dataset.worldGeometryDrawnIds = "invalid"; });
    expect(await flow.currentWorldDraw(geometry)).toBe(false);

    await expect(geometry.locator(`[data-outline-target=${JSON.stringify(previewNodeTarget("drawing"))}]`)).toHaveText("Ellipse");
    for (const edit of fixture.archive.connectionEdits) await setFlowNetwork(page, edit.online);
    const { case: firstVisit, operator, input, output, value } = fixture.firstVisit;
    expect(cases[firstVisit]).toBeDefined();
    expect(operators[operator]?.channels[input]).toBeDefined();
    expect(operators[operator]?.channels[output]).toBeDefined();
    const resultLabel = flow.text.ui("result");
    const portLabel = flow.text.channel(operator, output);
    const outlineButton = flow.node("n");
    await outlineButton.evaluate((button, v) => { button.textContent = v; }, "Number, value " + value);
    expect(matchesEvaluatedScalarV1(await outlineButton.textContent() ?? "", resultLabel, portLabel, value)).toBe(false);
    const statedResult = "Number, " + resultLabel + " " + portLabel + " " + value + " (number)";
    await outlineButton.evaluate((button, result) => { button.textContent = result; }, statedResult);
    await expect(outlineButton).toHaveAccessibleName(statedResult);
    expect(matchesEvaluatedScalarV1(await outlineButton.textContent() ?? "", resultLabel, portLabel, value)).toBe(true);
    const example = new URL(fixture.firstVisit.exampleUrl);
    expect(acceptanceEntry(example, fixture.firstVisit.case).href).toBe(fixture.firstVisit.publicUrl);
    expect(acceptanceEntry(example, "warm-open").href).toBe(fixture.firstVisit.exampleUrl);
    expect(example.href).toBe(fixture.firstVisit.exampleUrl);
    for (const language of ["en", "de"] as const) {
      const probe = new Flow(page, texts(language));
      const label = probe.text.ui("editInput").replace("{{name}}", "probe");
      await page.setContent(`<div data-surface-id="${fixture.surface}" data-host-snapshot-json="{}"><button></button><input type="text"></div>`);
      await probe.graph.locator("button").evaluate((button, name) => button.textContent = name, label);
      await probe.graph.locator("input").evaluate((input, name) => input.setAttribute("aria-label", name), label);
      probe.inspect = async () => {};
      await probe.set("n", "probe", 7, true);
      const measured = await page.evaluate(() => { const start = (window as unknown as { flowFirstVisitCommitMs?: number }).flowFirstVisitCommitMs; return start === undefined ? null : performance.now() - start; });
      expect(measured).not.toBeNull();
      expect(measured!).toBeGreaterThanOrEqual(0);
    }

    for (const profile of mobileCandidateCasesV1()) {
      const language = profile.language as Language;
      const context = await browser.newContext({ ...flowBrowserContextOptions(language), viewport: { width: profile.width, height: profile.height }, hasTouch: true, isMobile: true });
      try {
        const probe = await context.newPage();
        await probe.setContent('<button id="probe">Probe</button><output id="result"></output><script>document.getElementById("probe").onclick=()=>document.getElementById("result").textContent="activated"</script>');
        expect(await probe.evaluate(() => navigator.maxTouchPoints)).toBeGreaterThan(0);
        await probe.locator("#probe").press("Enter");
        await expect(probe.locator("#result")).toHaveText("activated");
        expect(probe.viewportSize()).toEqual({ width: profile.width, height: profile.height });
      } finally { await context.close(); }
    }
    const site = new URL("https://flow.test");
    const requests = watchSiteRequests(page, site, "fixture-release");
    await page.route(`${site.origin}/**`, async (route) => {
      switch (new URL(route.request().url()).pathname) {
        case "/offline": return route.abort("failed");
        case "/cancelled": return route.abort("aborted");
        case "/unavailable": return route.fulfill({ status: 503 });
        case "/r/fixture-release/denied.wasm": return route.fulfill({ status: 403 });
        case "/r/fixture-release/missing.js":
        case "/r/other/missing.js":
        case "/semio-backbone": return route.fulfill({ status: 404 });
        default: return route.fulfill({ body: "Flow" });
      }
    });
    await page.goto(site.href);
    await page.evaluate(async () => { await Promise.allSettled(["/cancelled", "/offline", "/unavailable", "/r/fixture-release/missing.js", "/r/fixture-release/denied.wasm", "/r/other/missing.js", "/semio-backbone"].map((path) => fetch(path))); });
    await expect.poll(() => requests.toSorted()).toEqual(["403 /r/fixture-release/denied.wasm", "404 /r/fixture-release/missing.js", "503 /unavailable", "net::ERR_FAILED /offline"]);
    const opening = await openingMetrics(page);
    expect(opening.navigationToGraphReadyMs).toBeGreaterThan(0);
    expect(opening.sameOriginRequests).toBeGreaterThan(0);
  } catch (error) {
    failures.push(String(error));
  } finally {
    await browser.close();
  }
  console.log(failures.length ? `dry run failed:\n${failures.join("\n")}` : "dry run passed: names found in source, helpers read the stand-in page");
  return failures.length === 0;
}

const noteFolder = flags.get("note-candidate");
if (flags.has("note-candidate") && (!noteFolder || address || flags.has("candidate") || flags.has("mobile-candidate") || flags.has("dry-run") || flags.has("locale") || flags.has("only"))) throw new Error("Give --note-candidate=<folder> for the separate diagnostic");
const mobileFolder = flags.get("mobile-candidate");
if (flags.has("mobile-candidate") && (!mobileFolder || address || flags.has("candidate") || flags.has("dry-run") || flags.has("locale") || flags.has("only"))) throw new Error("Give --mobile-candidate=<folder> for the separate diagnostic");
const candidateFolder = flags.get("candidate");
if (flags.has("candidate") && (!candidateFolder || address || flags.has("dry-run") || flags.has("locale") || flags.has("only"))) {
  throw new Error("Give --candidate=<folder> for the full acceptance run in English and German");
}
if (!flags.has("dry-run") && !address && !candidateFolder && !mobileFolder && !noteFolder) throw new Error("Give the app origin, --candidate=<folder>, or --dry-run");
const origin = address ? new URL(address) : null;
origin?.searchParams.set("example", "demo");
process.exit((await (noteFolder ? diagnoseNoteCandidate(noteFolder) : mobileFolder ? diagnoseMobileCandidate(mobileFolder) : candidateFolder ? acceptCandidate(candidateFolder) : flags.has("dry-run") ? dryRun() : run(origin!))) ? 0 : 1);
