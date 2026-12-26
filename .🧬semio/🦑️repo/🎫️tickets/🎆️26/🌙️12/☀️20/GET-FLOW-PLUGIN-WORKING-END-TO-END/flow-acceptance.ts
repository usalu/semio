/** 🎭️ End-to-end acceptance of Flow in a running app, through keyboard, pointer and search only.
 *
 * `repo tools exec --light bun -- <ticket>/flow-acceptance.ts <origin> [--only=a,b,…] [--locale=en,de]`
 * `repo tools exec --light bun -- <ticket>/flow-acceptance.ts --candidate=<published-folder> [--browser-channel=chrome]`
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
import { serveFlowSiteV1 } from "./site/serve.ts";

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
    slider: de ? "Schieberegler" : "Slider",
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

const escaped = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
const template = (text: string) => new RegExp(`^${escaped(text).replace("\\{\\{name\\}\\}", ".*")}`);
const numbers = (rows: readonly string[]) => rows.flatMap((row) => row.replace(/(\d),(\d)/g, "$1.$2").match(/-?\d+(\.\d+)?/g) ?? []).map(Number);

/** 🕹️ One Flow window, driven the way a person drives it. */
class Flow {
  readonly graph: Locator;
  constructor(readonly page: Page, readonly text: Texts) {
    this.graph = page.locator(`[data-surface-id="${fixture.surface}"][data-host-snapshot-json]`);
  }
  async open(origin: URL): Promise<void> {
    await this.page.goto(origin.href, { waitUntil: "domcontentloaded", timeout: 90_000 });
    await expect(this.graph).toBeVisible({ timeout: 90_000 });
    await expect.poll(async () => (await this.snapshot()).widgets.length).toBeGreaterThan(0);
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
    await this.graph.focus();
    await this.graph.press("f");
    const slider = query === "slider";
    await this.graph.getByRole("textbox").fill(slider ? this.text.slider : query);
    const options = this.graph.getByRole("option");
    await (slider ? options.filter({ hasText: /Slider|Schieberegler/ }) : options.filter({ has: this.page.getByText(query, { exact: true }) })).first().click();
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
  /** 🏷️ A node's distinct name, as its outline buttons state it. */
  async name(id: string): Promise<string> {
    const prefix = `${this.text.ui("duplicate")}: `;
    const button = this.graph.locator(`[data-graph-outline-node="${id}"]`).getByRole("button", { name: new RegExp(`^${escaped(prefix)}`) });
    return ((await button.textContent()) ?? "").slice(prefix.length);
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
  async set(id: string, label: string, value: number | string): Promise<void> {
    await this.inspect(id);
    const name = this.text.ui("editInput").replace("{{name}}", label);
    await this.graph.getByRole("button", { name: new RegExp(`^${escaped(name)}(: .*)?$`) }).first().press("Enter");
    const control = this.graph.getByRole("textbox", { name }).or(this.graph.getByRole("spinbutton", { name }));
    await control.fill(String(value));
    await control.press("Enter");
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

type Case = (flow: Flow, origin: URL, note: (key: string, value: unknown) => void) => Promise<void>;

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

const cases: Record<string, Case> = {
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
    const mixedOutline = mixed.getByRole("listbox", { name: flow.text.preview.outline, exact: true });
    const mixedRows = mixedOutline.getByRole("option");
    await expect(mixedRows).toHaveCount(2);
    await mixedOutline.press("End");
    await expect(mixedOutline).toHaveAttribute("aria-activedescendant", (await mixedRows.last().getAttribute("id"))!);
    await mixedOutline.press("Escape");
    await expect(mixed).toBeFocused();
    await flow.select([drawing]);
    const drawingSurface = await flow.preview("drawing");
    const outline = drawingSurface.getByRole("listbox", { name: flow.text.preview.outline, exact: true });
    await expect(outline.getByRole("option", { selected: true })).toHaveCount(1);
    await outline.press("Space");
    await flow.preview("geometry");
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
  f: async (flow, origin) => {
    const initial = await flow.snapshot();
    await build(flow);
    const own = await flow.added(initial);
    await flow.graph.focus();
    await flow.graph.press("ControlOrMeta+a");
    await flow.graph.press("ControlOrMeta+c");
    const second = new Flow(await flow.page.context().newPage(), flow.text);
    await second.open(origin);
    const before = await second.snapshot();
    await second.graph.focus();
    await second.graph.press("ControlOrMeta+v");
    await expect.poll(async () => (await second.added(before)).length).toBeGreaterThanOrEqual(own.length);
    const total = (await second.added(before)).find((widget) => widget.neuronKind === "math.sum")!.id;
    await second.shows(total, 34);
  },
  g: async (flow, origin) => {
    const program = await build(flow);
    const saved = await flow.snapshot();
    const download = flow.page.waitForEvent("download", { timeout: 30_000 });
    await flow.command(flow.text.labels.exportDocument, fixture.archive.exportCommand);
    const buffer = await readFile(await (await download).path());
    await flow.open(origin);
    const file = `flow${fixture.archive.extension}`;
    const chooser = flow.page.waitForEvent("filechooser", { timeout: 20_000 });
    await flow.command(flow.text.labels.importDocument, fixture.archive.importCommand);
    await (await chooser).setFiles({ name: file, mimeType: "application/octet-stream", buffer });
    await expect(flow.page.getByText(flow.text.labels.opened.replace("{file}", file), { exact: true })).toBeVisible({ timeout: 60_000 });
    await expect.poll(async () => (await flow.snapshot()).widgets.map(({ id, kind }) => `${id}:${kind}`)).toEqual(saved.widgets.map(({ id, kind }) => `${id}:${kind}`));
    expect((await flow.snapshot()).synapses).toEqual(saved.synapses);
    await flow.shows(program.total, 34);
    await flow.shows(program.written, 34);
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

/** 🌐️ Records site requests that hit a server error or fail to complete outside of cancellation. */
function watchSiteRequests(page: Page, origin: URL): string[] {
  const failures: string[] = [];
  page.on("response", (response) => {
    const url = new URL(response.url());
    if (url.origin === origin.origin && response.status() >= 500) failures.push(`${response.status()} ${url.pathname}`);
  });
  page.on("requestfailed", (request) => {
    const url = new URL(request.url());
    const reason = request.failure()?.errorText;
    if (url.origin === origin.origin && reason && reason !== "net::ERR_ABORTED") failures.push(`${reason} ${url.pathname}`);
  });
  return failures;
}

async function run(origin: URL, reportRoot = output): Promise<boolean> {
  const only = flags.get("only") ? flags.get("only")!.split(",") : Object.keys(cases);
  const languages = (flags.get("locale") ? flags.get("locale")!.split(",") : ["en", "de"]) as Language[];
  const report: Record<string, unknown>[] = [];
  await mkdir(reportRoot, { recursive: true });
  const args = ["--enable-unsafe-webgpu", "--enable-gpu", ...(process.platform === "darwin" ? ["--use-angle=metal"] : [])];
  const browser = await chromium.launch({ channel: browserChannel, args });
  try {
    for (const language of languages) {
      for (const id of only) {
        const options = { locale: language === "de" ? "de-DE" : "en-US", viewport: { width: 1600, height: 1000 }, acceptDownloads: true, permissions: ["clipboard-read", "clipboard-write"] };
        const context: BrowserContext = await browser.newContext(options);
        await context.addInitScript(() => performance.setResourceTimingBufferSize(2000));
        const page = await context.newPage();
        const requestFailures = watchSiteRequests(page, origin);
        const errors: string[] = [];
        page.on("pageerror", (error) => errors.push(error.message));
        page.on("console", (message) => void (message.type() === "error" && errors.push(message.text())));
        const entry: Record<string, unknown> = { case: id, language, errors, requestFailures };
        const started = Date.now();
        try {
          const flow = new Flow(page, texts(language));
          await flow.open(origin);
          entry.opening = await openingMetrics(page);
          await cases[id]!(flow, origin, (key, value) => (entry[key] = value));
          if (errors.length || requestFailures.length) throw new Error(`the page reported ${errors.length} application error(s) and ${requestFailures.length} site request failure(s)`);
          entry.status = "passed";
        } catch (error) {
          entry.status = "failed";
          entry.error = String(error instanceof Error ? error.message : error).slice(0, 2000);
          entry.accessibility = (await page.locator("body").ariaSnapshot().catch(() => "")).slice(0, 6000);
        }
        entry.ms = Date.now() - started;
        entry.screenshot = `${id}-${language}.png`;
        await page.screenshot({ path: join(reportRoot, String(entry.screenshot)) }).catch(() => {});
        await context.close();
        report.push(entry);
        console.log(`${id} ${language}: ${entry.status}${entry.inputToValueMs === undefined ? "" : `, input to value ${Math.round(entry.inputToValueMs as number)} ms`}${entry.error ? ` — ${String(entry.error).split("\n")[0]}` : ""}`);
        await writeFile(join(reportRoot, "report.json"), JSON.stringify({ origin: origin.href, cases: report, gaps: GAPS }, null, 1));
      }
    }
  } finally {
    await browser.close();
  }
  const failed = report.filter((entry) => entry.status !== "passed").length;
  console.log(`${report.length - failed}/${report.length} passed; report and pictures in ${reportRoot}`);
  return failed === 0;
}

/** 📌️ Binds a complete bilingual run to the exact publication checked by the browser. */
async function acceptCandidate(folder: string): Promise<boolean> {
  const { SITE_MANIFEST, readSitePromotionCandidateV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts");
  const candidate = await realpath(folder);
  const receiptPath = join(candidate, SITE_MANIFEST);
  const receiptHash = async () => createHash("sha256").update(await readFile(receiptPath)).digest("hex");
  const receiptSha256 = await receiptHash();
  const checked = await readSitePromotionCandidateV1(candidate, receiptSha256);
  await mkdir(output, { recursive: true });
  const reportRoot = await mkdtemp(join(output, `release-${checked.release}-`));
  const acceptedFile = join(reportRoot, "accepted-candidate.json");
  const temporary = `${acceptedFile}.new`;
  const server = await serveFlowSiteV1(candidate, 0, new Map(checked.files.map(({ path, sha256 }) => [path, sha256])));
  try {
    server.origin.searchParams.set("example", "demo");
    if (!await run(server.origin, reportRoot)) return false;
    if (await receiptHash() !== receiptSha256) throw new Error("The publication receipt changed during browser acceptance");
    await writeFile(temporary, JSON.stringify({ candidate, release: checked.release, receiptSha256, languages: ["en", "de"], cases: Object.keys(cases) }, null, 2) + "\n");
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
        data-meshes-json='[{"id":"wire","data":{"edgePositions":[0,0,0,1,1,0]}},{"id":"mesh","data":{"positions":[0,0,0,1,0,0,0,1,0],"indices":[0,1,2]}},{"id":"pending","data":{}}]'><canvas></canvas></div>`);
    const flow = new Flow(page, texts("en"));
    await flow.shows("n", 34.5);
    expect((await flow.added({ widgets: [], synapses: [] })).map((widget) => widget.id)).toEqual(["n"]);
    expect(await flow.values("n")).not.toContain(2);
    await flow.preview("drawing");
    expect(await flow.previewedNodes(await flow.preview("geometry"))).toEqual(["drawing", "box"]);
    const site = new URL("https://flow.test");
    const requests = watchSiteRequests(page, site);
    await page.route(`${site.origin}/**`, async (route) => {
      switch (new URL(route.request().url()).pathname) {
        case "/offline": return route.abort("failed");
        case "/cancelled": return route.abort("aborted");
        case "/unavailable": return route.fulfill({ status: 503 });
        default: return route.fulfill({ body: "Flow" });
      }
    });
    await page.goto(site.href);
    await page.evaluate(async () => { await Promise.allSettled(["/cancelled", "/offline", "/unavailable"].map((path) => fetch(path))); });
    await expect.poll(() => requests.toSorted()).toEqual(["503 /unavailable", "net::ERR_FAILED /offline"]);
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

const candidateFolder = flags.get("candidate");
if (flags.has("candidate") && (!candidateFolder || address || flags.has("dry-run") || flags.has("locale") || flags.has("only"))) {
  throw new Error("Give --candidate=<folder> for the full acceptance run in English and German");
}
if (!flags.has("dry-run") && !address && !candidateFolder) throw new Error("Give the app origin, --candidate=<folder>, or --dry-run");
const origin = address ? new URL(address) : null;
origin?.searchParams.set("example", "demo");
process.exit((await (candidateFolder ? acceptCandidate(candidateFolder) : flags.has("dry-run") ? dryRun() : run(origin!))) ? 0 : 1);
