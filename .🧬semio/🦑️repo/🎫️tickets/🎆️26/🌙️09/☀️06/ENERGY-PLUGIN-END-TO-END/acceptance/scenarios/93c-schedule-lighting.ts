/** 💡 The authored daily profile controls the completed lighting end-use meter. */
import {readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {INSPECTOR, ready, shows, until, type Context, type Scenario} from "../lib.ts";
import {annualFromWindow, energyModel, fresh, openFile, results, section, table} from "../files.ts";
import {control, families, listed, open, pick, redo, undo} from "../model.ts";
import oracle from "../../schedule-lighting-oracle.json";

const TITLE = "Exact lighting schedule";
const SCHEDULE_ID = 900;
const PROFILE = "entity.hourly_values.input";
const LIGHTING = /^Interior lighting(?: \(approximate\))?$/u;

type BaseModel = {
  zones: {id: number; multiplier: number}[];
  surfaces: {class: string; zone_id: number; vertices_m: number[][]}[];
  run_period: Record<string, unknown>;
  schedules: Record<string, unknown>;
};

/** 🧰 Build a one-day case on the owned geometry with exactly 1 kW of lighting. */
export function lightingModel(base: BaseModel) {
  const zone = base.zones[0];
  if (base.zones.length !== 1 || zone?.multiplier !== 1) throw Error("expected one unmultiplied BESTEST zone");
  const floor = base.surfaces.find(row => row.class === "Floor");
  if (!floor || floor.zone_id !== zone.id) throw Error("expected a floor owned by the lighting zone");
  const ring = floor.vertices_m;
  const area = Math.abs(ring.reduce((sum, point, index) => {
    const next = ring[(index + 1) % ring.length]!;
    return sum + point[0]! * next[1]! - point[1]! * next[0]!;
  }, 0)) / 2;
  if (area !== 48) throw Error("unexpected BESTEST zone floor area");
  const model = {
    ...base,
    name: TITLE,
    run_period: {...base.run_period, start_month: 1, start_day: 1, end_month: 1, end_day: 1},
    schedules: {...base.schedules, daily: [{id: SCHEDULE_ID, hourly_values: oracle.full.schedule, interpolation: "Discrete", limits: null}]},
    lighting: [{id: 901, zone_id: zone.id, schedule_id: SCHEDULE_ID, watts_per_area: oracle.installedWatts / area,
      radiant_fraction: 0.4, visible_fraction: 0.2, return_air_fraction: 0}],
  };
  return {schema: "energy.model", model, referencedModel: null, weatherLink: null};
}

/** 🔢 Read only the lighting end-use total from the correct units and row. */
export function lightingKwh(result: {columns: string[]; rows: string[][]} | null): number | null {
  if (!result?.columns[1]?.includes("kWh")) return null;
  const rows = result.rows.filter(row => LIGHTING.test(row[0] ?? ""));
  const shown = rows[0]?.[1]?.trim();
  return rows.length === 1 && shown && /^\d+(?:\.\d+)?$/u.test(shown) ? Number(shown) : null;
}

/** 🕒 Read the stored profile as 24 ordered, finite fractions. */
export function matchesProfile(text: string, schedule: number[]): boolean {
  const cells = text.split(",").map(value => value.trim());
  return cells.length === schedule.length && cells.every((cell, index) => cell !== "" && Number(cell) === schedule[index]);
}

async function selectProfile(context: Context): Promise<boolean> {
  const family = families().find(family => family.family === "daily")!;
  const row = (await listed(context, family)).find(row => row.key === `s${SCHEDULE_ID}` || row.text.includes(`Daily schedule ${SCHEDULE_ID}`));
  return Boolean(row && await pick(context, row.key));
}

const waitProfile = (context: Context, expected: number[]) => until(async () => {
  const input = await control(context, PROFILE);
  return input && matchesProfile(await input.inputValue({timeout: 2000}), expected);
}, 20_000, 250);

async function runAndRead(context: Context, label: string, expected: number): Promise<boolean> {
  if (!context.check(`${label}: a new run completes`, await annualFromWindow(context))) return false;
  if (!context.check(`${label}: summary opens`, await results(context) && await section(context, /^Annual summary$/u))) return false;
  const observed = await until(async () => {
    const read = lightingKwh(await table(context));
    return read === null ? null : {read};
  }, 15_000, 150);
  return context.check(`${label}: interior lighting gives ${expected} kWh`, observed?.value.read === expected,
    observed ? `${observed.value.read} kWh` : "end-use row missing");
}

export const scenario: Scenario = {id: "schedule-lighting", title: "Author a daily lighting schedule and verify the completed energy result", async run(context) {
  if (!context.check("English editor ready", await fresh(context))) return;
  const fixture = lightingModel(JSON.parse(readFileSync(energyModel("tests", "fixtures", "bestest-600", "model.json"), "utf8")));
  const path = join(context.out, "exact-lighting-schedule.json");
  writeFileSync(path, JSON.stringify(fixture));
  const refusal = await openFile(context, path);
  if (!context.check("one-day fixture opens", !refusal && await shows(context, /Exact lighting schedule/u, 30_000), refusal ?? "")) return;
  if (!await runAndRead(context, "original profile", oracle.full.oneDayKwh)) return;
  if (!context.check("daily schedule selected", await selectProfile(context) && await waitProfile(context, oracle.full.schedule))) return;
  const input = await control(context, PROFILE);
  if (!context.check("hourly schedule is editable", input && await input.isEditable())) return;
  await input.fill(oracle.edited.schedule.join(", "));
  await input.press("Tab");
  if (!context.check("edited values published", await selectProfile(context) && await waitProfile(context, oracle.edited.schedule))) return;
  await undo(context);
  if (!context.check("one undo restores the original profile", await selectProfile(context) && await waitProfile(context, oracle.full.schedule))) return;
  await redo(context);
  if (!context.check("one redo restores the edited profile", await selectProfile(context) && await waitProfile(context, oracle.edited.schedule))) return;
  if (!await runAndRead(context, "edited profile", oracle.edited.oneDayKwh)) return;
  if (!context.check("daily schedule selected for one-hour editing", await selectProfile(context))) return;
  await open(context, INSPECTOR, "profile.hours");
  const hour = await control(context, `profile.hour.${oracle.hourEdit.index}.input`);
  if (!context.check("the 08:00 input is individually editable", hour && await hour.isEditable())) return;
  await hour.fill(String(oracle.hourEdit.schedule[oracle.hourEdit.index]));
  await hour.press("Tab");
  if (!context.check("the one-hour edit preserves every other value", await selectProfile(context) && await waitProfile(context, oracle.hourEdit.schedule))) return;
  if (!await runAndRead(context, "one-hour edit", oracle.hourEdit.oneDayKwh)) return;
  await context.shot("lighting-end-use");
  await context.page.reload();
  if (!context.check("editor and edited profile survive reload", await ready(context) && await selectProfile(context) && await waitProfile(context, oracle.hourEdit.schedule))) return;
  await runAndRead(context, "reloaded profile", oracle.hourEdit.oneDayKwh);
}};
