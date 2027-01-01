import {expect, test} from "bun:test";
import Ajv from "ajv";
import {all, create} from "mathjs";

const fixture = await Bun.file("✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/🧪️tests/🧫️fixtures/opaque-chain.json").json();
const schema = await Bun.file("✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/🧪️tests/🧫️fixtures/opaque-chain.schema.json").json();

test("wall and door layer thermal properties match independent high precision arithmetic", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const math = create(all, {number: "BigNumber", precision: 48});
  for (const row of fixture.cases) {
    const resistance = row.layers.reduce((sum: any, layer: any) => math.add(sum, math.divide(math.bignumber(layer.thickness), math.bignumber(layer.conductivity))), math.bignumber(0));
    const capacity = row.layers.reduce((sum: any, layer: any) => math.add(sum, math.multiply(math.multiply(math.bignumber(layer.thickness), math.bignumber(layer.density)), math.bignumber(layer.heat))), math.bignumber(0));
    expect(math.number(math.divide(1, resistance))).toBeCloseTo(row.conductance, 13);
    expect(math.number(capacity)).toBeCloseTo(row.capacity, 8);
  }
});
