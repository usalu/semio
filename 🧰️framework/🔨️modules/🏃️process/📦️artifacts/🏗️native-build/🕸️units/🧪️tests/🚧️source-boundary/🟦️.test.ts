import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readCargoCompilationGraphV1 } from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };
import cargo from "../🧫️fixtures/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

const { units, roots } = cargo.cases[0]!;
const raw = { version: 1, units, roots };
const base = readCargoCompilationGraphV1(raw, cargo.metadata, "/repo");
const valid = new Ajv({ strict: false }).compile(schema);

for (const { name, boundary, accepted } of fixture.cases) {
  test(name, () => {
    const packages = cargo.metadata.packages.map((owner) =>
      owner.name === "consumer"
        ? { ...owner, metadata: { semio: { "rust-source-boundary": boundary } } }
        : owner,
    );
    const shape = {
      ...base,
      units: base.units.map((unit) => unit.packageName === "consumer" ? { ...unit, boundary } : unit),
    };

    expect(valid(shape), JSON.stringify(valid.errors)).toBe(accepted);
    const project = () => readCargoCompilationGraphV1(raw, { ...cargo.metadata, packages }, "/repo");
    if (accepted) expect(project().units.find((unit) => unit.packageName === "consumer")?.boundary).toEqual(boundary);
    else expect(project).toThrow("Closed Cargo compilation graph refused");
  });
}
