/** 🏢️ A generated office building above the 256 KiB member bound is opened, edited, saved, reloaded and exported with every zone and surface.
 * `ENERGY_LARGE_ZONES` sets the zone count (default 1000, whose pack is above 256 KiB), see `document-size-limit.md`. */
import {readFileSync, writeFileSync} from "node:fs";
import timingContract from "../timing-contract.json";
import {join} from "node:path";
import {ARTIFACT, boot, fill, panel, rows, select, text, until, type Context, type Scenario} from "../lib.ts";
import {command, download, energyModel, fresh, openFile} from "../files.ts";

const STOREYS = 5, ZONES = Number(process.env.ENERGY_LARGE_ZONES ?? timingContract.largeModelZones), RENAMED = "Large model zone";
const REFUSAL = /too large|zu groß|was not (?:saved|opened)|nicht (?:gespeichert|geöffnet)|read-only|schreibgeschützt|% full|% voll|Nothing was imported|could not|konnte nicht|refused|abgelehnt|failed|fehlgeschlagen/iu;

type Entity = Record<string, any>;
type Model = Record<string, any>;

const tag = (zone: number, per: number): string => `${Math.floor(zone / per) + 1}.${String(zone % per + 1).padStart(3, "0")}`;

/** 🏗️ The native JSON document of perimeter offices on five storeys, each with six surfaces, one window, gains, infiltration and conditioning. */
export function office(zones: number): {schema: string; model: Model; referencedModel: null; weatherLink: null} {
  const base: Model = JSON.parse(readFileSync(energyModel("tests", "fixtures", "bestest-600", "model.json"), "utf8"));
  const per = Math.ceil(zones / STOREYS), model: Model = {...structuredClone(base), name: `Office ${STOREYS} storeys ${zones} zones`};
  for (const key of ["zones", "surfaces", "fenestrations", "equipment", "lighting", "people", "infiltrations", "thermostats", "ideal_loads"]) model[key] = [];
  for (let z = 0; z < zones; z++) {
    const storey = Math.floor(z / per), slot = z % per, x0 = 4 * slot, x1 = x0 + 4, z0 = 3 * storey, z1 = z0 + 3, id = 1000 + z, name = tag(z, per);
    model.zones.push({...base.zones[0], id, name: `Office ${name}`, volume_m3: 60});
    const quads: [string, Entity, number[][]][] = [
      ["South Wall", base.surfaces[0], [[x0, 0, z0], [x1, 0, z0], [x1, 0, z1], [x0, 0, z1]]],
      ["East Wall", base.surfaces[0], [[x1, 0, z0], [x1, 5, z0], [x1, 5, z1], [x1, 0, z1]]],
      ["North Wall", base.surfaces[0], [[x1, 5, z0], [x0, 5, z0], [x0, 5, z1], [x1, 5, z1]]],
      ["West Wall", base.surfaces[0], [[x0, 5, z0], [x0, 0, z0], [x0, 0, z1], [x0, 5, z1]]],
      ["Roof", base.surfaces[4], [[x0, 0, z1], [x1, 0, z1], [x1, 5, z1], [x0, 5, z1]]],
      ["Floor", base.surfaces[5], [[x0, 0, z0], [x0, 5, z0], [x1, 5, z0], [x1, 0, z0]]],
    ];
    quads.forEach(([label, template, vertices_m], i) => model.surfaces.push({...template, id: 100_000 + 6 * z + i, name: `${label} ${name}`, zone_id: id, vertices_m}));
    model.fenestrations.push({...base.fenestrations[0], id: 200_000 + z, name: `Window ${name}`, surface_id: 100_000 + 6 * z, area_m2: 4});
    model.equipment.push({...base.equipment[0], id: 300_000 + z, zone_id: id});
    model.lighting.push({id: 400_000 + z, zone_id: id, schedule_id: 1, watts_per_area: 8, radiant_fraction: 0.4, visible_fraction: 0.2, return_air_fraction: 0});
    model.people.push({id: 450_000 + z, zone_id: id, schedule_id: 1, activity_schedule_id: 1, people_per_area: 0.1, sensible_fraction: 0.6, latent_fraction: 0.4, radiant_fraction: 0.3});
    model.infiltrations.push({...base.infiltrations[0], id: 500_000 + z, zone_id: id});
    model.thermostats.push({...base.thermostats[0], id: 600_000 + z, zone_id: id});
    model.ideal_loads.push({...base.ideal_loads[0], id: 700_000 + z, zone_id: id});
  }
  return {schema: "energy.model", model, referencedModel: null, weatherLink: null};
}

/** 🗒️ The lines of the page that tell a refusal or a warning, verbatim. */
const refusals = async (context: Context): Promise<string> => (await text(context)).split("\n").filter(line => REFUSAL.test(line)).slice(0, 6).join(" | ").slice(0, 600);

const listed = async (context: Context, name: string): Promise<boolean> => (await panel(context, "artifact")).some(row => row.text.includes(name));

/** ⚖️ Exports the shown document as JSON and compares counts and a few values with the generated model. */
async function compare(context: Context, when: string, expected: Model): Promise<void> {
  const file = await download(context, () => command(context, "export-model", [{id: "format", label: /^(File format|Dateiformat)$/u, value: "JSON", option: true}]));
  if (!context.pending(`${when}: model exports`, file, file ? `${file.text.length} characters` : await refusals(context) || "no download")) return;
  const document = JSON.parse(file!.text), model: Model = document.model ?? document;
  for (const key of ["zones", "surfaces", "fenestrations", "lighting", "people"]) context.pending(`${when}: ${key} count`, model[key]?.length === expected[key].length, `${model[key]?.length} of ${expected[key].length}`);
  for (const [key, id, field] of [["zones", 1000, "name"], ["zones", 1000 + ZONES - 1, "name"], ["surfaces", 100_000 + 6 * ZONES - 2, "vertices_m"], ["fenestrations", 200_000 + ZONES - 1, "area_m2"]] as const) {
    const shown = JSON.stringify(model[key]?.find((entry: Entity) => entry.id === id)?.[field]), wanted = JSON.stringify(expected[key].find((entry: Entity) => entry.id === id)[field]);
    context.pending(`${when}: ${key} ${id} ${field}`, shown === wanted, `${shown} / ${wanted}`);
  }
}

export const scenario: Scenario = {id: "large-model", title: "A large building is opened, saved, reloaded and keeps every zone and surface", async run(context) {
  if (!context.check("shell ready", await fresh(context))) return;
  const document = office(ZONES), content = JSON.stringify(document), path = join(context.out, `office-${ZONES}.json`), first = document.model.zones[0].name as string;
  writeFileSync(path, content);
  context.measure("large model file", content.length / 1024, "KiB");
  const start = performance.now();
  const refused = await openFile(context, path);
  if (!context.pending("large model accepted by the file dialog", !refused, refused ?? "")) return;
  const opened = await until(async () => await listed(context, first), 600_000, 1000);
  if (opened) context.measure("large model open", performance.now() - start);
  await context.shot("opened");
  if (!context.pending("large model opens", opened, opened ? "" : await refusals(context) || "no zone row and no refusal within 600 s")) return;
  await compare(context, "opened", document.model);
  const row = await select(context, "zone", new RegExp(first.replace(/\./gu, "\\."), "u"));
  if (context.pending("first zone selected", row, row ?? "no zone form")) {
    const editStarted = performance.now();
    const committed = await fill(context, "zone.name.input", RENAMED);
    const visible = committed && await until(async () => (await rows(context, ARTIFACT)).some(row => row.text.includes(RENAMED)), 60_000);
    if (visible) {
      context.measure("large model edit to visible", performance.now() - editStarted);
      document.model.zones[0].name = RENAMED;
    }
    context.pending("edit shows", visible, visible ? "" : await refusals(context));
  }
  await context.page.waitForTimeout(15_000);
  const notice = await refusals(context);
  context.pending("saved without a size refusal", !/too large|zu groß|not saved|nicht gespeichert/iu.test(notice), notice);
  await context.shot("saved");
  const reloadStarted = performance.now();
  await boot(context);
  const kept = await until(async () => await listed(context, document.model.zones[0].name), 600_000, 1000);
  if (kept) context.measure("large model reload", performance.now() - reloadStarted);
  await context.shot("reloaded");
  if (!context.pending("large model kept after reload", kept, await refusals(context) || "not restored and no refusal")) return;
  await compare(context, "reloaded", document.model);
}};
