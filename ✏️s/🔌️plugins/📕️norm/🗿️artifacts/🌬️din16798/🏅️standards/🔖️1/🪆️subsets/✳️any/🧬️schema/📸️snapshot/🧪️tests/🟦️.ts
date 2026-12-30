/** 🛂️ The limits of the snapshot schema: Ajv and the wire reader refuse the same values and admit the same boundaries. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../🔣️.json";
import { parseDin16798Snapshot } from "../🟦️.ts";
import limits from "./🧫️fixtures/🛂️limits.json";
import fixture from "../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json";
import airflow from "../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/envelope-wind.json";
import hourly from "../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/⏱️hourly.json";
import local from "../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🌡️local.json";
import steadyPressure from "../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/steady-pressure.json";

const { hours, sample, ...evidence } = hourly;
const complete = () => {
  const [zone, ...zones] = fixture.zones;
  return structuredClone({ ...fixture, ...airflow, steadyPressure, zones: [{ ...zone, localThermalComfort: local, hourlyComfort: { ...evidence, samples: Array.from({ length: hours }, () => ({ ...sample })) } }, ...zones] });
};
const accepts = (value: unknown) => { try { parseDin16798Snapshot(value); return true; } catch { return false; } };

test("Ajv and the snapshot reader judge every schema limit alike", () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  expect(validate(complete())).toBe(true);
  for (const row of limits.cases) for (const admitted of [false, true]) {
    const document = complete();
    const key = row.path.at(-1)!;
    const owner = row.path.slice(0, -1).reduce<any>((node, part) => node[part], document);
    const items = admitted ? row.admittedItems : row.forbiddenItems;
    owner[key] = items === undefined ? (admitted ? row.admitted : row.forbidden) : Array.from({ length: items }, () => structuredClone(owner[key][0]));
    const name = `${row.path.join(".")} ${row.limit}`;
    expect([name, validate(document), accepts(document)]).toEqual([name, admitted, admitted]);
  }
}, 60_000);
