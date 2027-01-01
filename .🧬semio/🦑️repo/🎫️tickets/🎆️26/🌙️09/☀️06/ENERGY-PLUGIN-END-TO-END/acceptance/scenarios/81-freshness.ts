/** 🧊️ An edited model drops stale surface colours and refuses surface export until a fresh run finalizes. */
import {MODEL, shows, text, until, type Context, type Scenario} from "../lib.ts";
import {annualFromWindow, command, csv, download, fresh, results, resultsExample} from "../files.ts";
import {control, deselect, families, listed, pick} from "../model.ts";

const MODEL_TAB = '[data-slot="mode-dock-tab"][data-window-id="energy.model.3d"] [role="tab"]';
const LEGEND = '[data-ui-node-key="energy.model.3d.legend"], [id$="energy.model.3d.legend"]';
const OUTDATED = /OUTDATED: the model or settings changed/u;
const REFUSAL = /energy\.export\.outdated|Simulation results are outdated\. Run the simulation again before exporting\./u;
const HEADERS = "id,name,conductionLossKwh,conductionGainKwh,solarTransmittedKwh,solarAbsorbedKwh";

async function preview(context: Context, coloured: boolean): Promise<string | null> {
  const scene = context.page.locator(MODEL).first();
  const legend = context.page.locator(LEGEND).first();
  if (!await scene.isVisible() && !await context.page.locator(MODEL_TAB).first().click({timeout: 8000}).then(() => true, () => false)) return null;
  const found = await until<string | null>(async () => {
    if (!await scene.isVisible() || await legend.isVisible() !== coloured) return null;
    return scene.evaluate((node: HTMLElement) => {
      const meshes: {id: string; data?: {colors?: number[]}}[] = JSON.parse(node.getAttribute("data-meshes-json") ?? "[]");
      const colours = meshes.filter(mesh => mesh.id.startsWith("energy-surface-") && mesh.data?.colors?.length).map(mesh => JSON.stringify([mesh.id, mesh.data!.colors!.map(value => Math.round(value * 1e7))])).sort();
      return colours.length ? JSON.stringify(colours) : null;
    });
  }, 20_000, 200);
  return found?.value ?? null;
}

const exportSurfaces = (context: Context) => command(context, "export-surface-results", [{id: "format", label: /^File format$/u, value: "CSV", option: true}]);

async function surfaceRows(context: Context): Promise<string[][] | null> {
  const file = await download(context, () => exportSurfaces(context));
  if (!file?.name.endsWith("-surfaces.csv")) return null;
  const records = csv(file.text);
  const header = records.findIndex(row => row.join(",") === HEADERS);
  if (header < 0) return null;
  const rows = records.slice(header + 1).filter(row => row.some(Boolean));
  return rows.length && rows.every(([id, name, ...values]) => /^\d+$/u.test(id ?? "") && name && values.length === 4 && values.every(value => value.trim() !== "" && Number.isFinite(Number(value)))) ? rows : null;
}

export const scenario: Scenario = {id: "surface-freshness", title: "Surface preview and export follow the active model revision", async run(context) {
  if (!context.check("BESTEST 600 opens", await fresh(context) && await resultsExample(context, "600"))) return;
  const plain = await preview(context, false);
  if (!context.check("unrun model has a visible plain preview", plain)) return;
  if (!context.check("first annual run finalizes", await annualFromWindow(context))) return;
  const painted = await preview(context, true);
  if (!context.check("fresh result changes the mesh colours and shows its legend", painted && painted !== plain)) return;
  const rankHelp = context.page.locator('[data-ui-node-key="energy.model.3d.legend.rank-help"], [id$="energy.model.3d.legend.rank-help"]').first();
  const expectedHelp = "Colours rank the run’s surfaces; equal colour steps do not mean equal energy differences. The endpoints show the smallest and largest values.";
  context.check("ranked scale explains that equal colours do not imply equal energy differences", await rankHelp.isVisible() && (await rankHelp.textContent())?.trim() === expectedHelp);

  const first = await surfaceRows(context);
  if (!context.check("first surface export contains numeric results", first)) return;

  await deselect(context);
  const zones = families().find(family => family.family === "zones")!;
  const zone = (await listed(context, zones))[0];
  if (!context.check("zone selected for a document edit", zone && await pick(context, zone.key))) return;
  const name = await control(context, "zone.name.input");
  if (!context.check("zone name is editable", name)) return;
  const updatedName = "Zone renamed after simulation";
  await name!.fill(updatedName);
  await name!.press("Enter");
  if (!context.check("rename commits on the current model", await until(async () => (await listed(context, zones)).some(entry => entry.text.includes(updatedName)), 10_000, 200))) return;
  if (!context.check("results window reports the current model is outdated", await results(context) && await shows(context, OUTDATED, 20_000))) return;
  context.check("outdated model restores plain mesh colours and hides the legend", await preview(context, false) === plain);
  if (!context.check("no export refusal precedes the request", !REFUSAL.test(await text(context)))) return;

  const blockedDownloads: string[] = [];
  const watchDownload = (file: {suggestedFilename(): string}) => blockedDownloads.push(file.suggestedFilename());
  context.page.on("download", watchDownload);
  try {
    if (context.check("stale surface export can be submitted", await exportSurfaces(context))) context.check("stale surface export is explicitly refused", await shows(context, REFUSAL, 15_000));
    if (!context.check("second annual run finalizes", await annualFromWindow(context))) return;
    context.check("refused export produced no download", blockedDownloads.length === 0, blockedDownloads.join(", "));
  } finally {
    context.page.off("download", watchDownload);
  }
  context.check("fresh rerun restores the mesh colours and legend", await preview(context, true) === painted);
  const second = await surfaceRows(context);
  context.check("fresh rerun exports the same physics after a zone rename", second && JSON.stringify(second) === JSON.stringify(first));
}};
