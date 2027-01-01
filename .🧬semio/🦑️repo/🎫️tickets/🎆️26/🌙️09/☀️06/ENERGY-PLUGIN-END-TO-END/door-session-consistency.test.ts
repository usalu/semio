import {expect, test} from "bun:test";

const rust = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/🦀️.rs").text();
const definition = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️simulation-session/🔣️.json").json();

test("door and overlap issues share code, identifier and both translations", () => {
  const values = rust.slice(rust.indexOf("impl EnergySimulationRunReason {")).match(/pub const ALL: \[Self; \d+\] = \[(.*?)\];/s)?.[1];
  expect(values).toBeDefined();
  const cases = [...values!.matchAll(/Self::ModelRefused\(ModelRule::(\w+)\)|Self::(\w+)/g)].map(match => match[1] ?? match[2]);
  const reasons = definition["x-semio-toolRun"].reasons;
  for (const [offset, variant] of ["DuplicateDoor", "DoorHost", "DoorProperties", "DoorConstruction", "DoorPolygon", "OpeningArea", "OpeningPair", "DoorThermalUnsupported", "OpeningOverlap"].entries()) {
    const code = 50 + offset;
    expect(cases[code]).toBe(variant);
    const id = rust.match(new RegExp("ModelRule::" + variant + " => \"([^\"]+)\""))?.[1];
    const label = rust.match(new RegExp("ModelRule::" + variant + " => LocalizedLabel::native\\(\"([^\"]+)\", \"([^\"]+)\"\\)"));
    const record = reasons.find((row: any) => row.code === code);
    expect(record?.id).toBe(id);
    expect(record?.en).toBe(label?.[1]);
    expect(record?.de).toBe(label?.[2]);
    expect(record?.verdict).toBe("danger");
  }
});
