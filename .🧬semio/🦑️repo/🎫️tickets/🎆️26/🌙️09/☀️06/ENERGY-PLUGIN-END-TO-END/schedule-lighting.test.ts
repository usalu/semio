import {expect, test} from "bun:test";
import Ajv from "ajv";
import {join} from "node:path";
import {energyModel} from "./acceptance/files.ts";
import {ANY} from "./acceptance/model.ts";
import {lightingKwh, lightingModel, matchesProfile} from "./acceptance/scenarios/93c-schedule-lighting.ts";
import oracle from "./schedule-lighting-oracle.json";

test("the browser fixture applies the simulator profiles to a one-day 1 kW zone", async () => {
  const base = await Bun.file(energyModel("tests", "fixtures", "bestest-600", "model.json")).json();
  const {model} = lightingModel(base);
  expect(model.run_period).toMatchObject({start_month: 1, start_day: 1, end_month: 1, end_day: 1});
  expect(model.lighting[0]!.watts_per_area * 48).toBe(oracle.installedWatts);
  expect(model.lighting[0]!.schedule_id).toBe(model.schedules.daily[0]!.id);
  expect(model.schedules.daily[0]!.hourly_values).toEqual(oracle.full.schedule);
  for (const profile of [oracle.full, oracle.edited, oracle.hourEdit]) {
    expect(profile.schedule.reduce((sum, part) => sum + part, 0) * oracle.installedWatts / 1000).toBe(profile.oneDayKwh);
  }
  expect(oracle.hourEdit.schedule.flatMap((value, index) => value === oracle.edited.schedule[index] ? [] : [index])).toEqual([oracle.hourEdit.index]);
});

test("the scenario checks profile order and requires the lighting result in kWh", () => {
  expect(matchesProfile(oracle.edited.schedule.join(", "), oracle.edited.schedule)).toBe(true);
  expect(matchesProfile(oracle.edited.schedule.toReversed().join(", "), oracle.edited.schedule)).toBe(false);
  expect(matchesProfile(oracle.edited.schedule.join(", ").replace(/^0/u, ""), oracle.edited.schedule)).toBe(false);
  const columns = ["Item", "Value [kWh unless stated]"];
  expect(lightingKwh({columns, rows: [["Interior lighting", "10"], ["Site energy consumption", "24"]]})).toBe(10);
  expect(lightingKwh({columns, rows: [["Site energy consumption", "10"]]})).toBeNull();
  expect(lightingKwh({columns, rows: [["Interior lighting", "10"], ["Interior lighting (approximate)", "10"]]})).toBeNull();
  expect(lightingKwh({columns: ["Item", "Value [kBtu]"], rows: [["Interior lighting", "10"]]})).toBeNull();
  expect(lightingKwh({columns, rows: [["Interior lighting", ""]]})).toBeNull();
});

test("the native mutation schema binds the complete 24-hour edit to one schedule", async () => {
  const file = join(ANY, "🧬️schema/🧬️mutations/🕒️day-schedule/🕔️replace-hourly-values/🧬️schema/🔣️.json");
  const validate = new Ajv({strict: false}).compile(await Bun.file(file).json());
  const mutation = {mutation: "replaceDailyScheduleHourlyValues", id: 900, newHourlyValues: oracle.hourEdit.schedule};
  expect(validate(mutation)).toBe(true);
  expect(validate({...mutation, newHourlyValues: mutation.newHourlyValues.slice(0, 23)})).toBe(false);
  expect(validate({...mutation, newHourlyValues: [...mutation.newHourlyValues, 0]})).toBe(false);
  expect(validate({...mutation, newHourlyValues: [null, ...mutation.newHourlyValues.slice(1)]})).toBe(false);
});
