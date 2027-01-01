import { test, expect } from "bun:test";
import { all, create } from "mathjs";

test("EnergyPlus distinct opaque faces agree with independent resistance arithmetic", async () => {
  const x = await Bun.file("✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/🧪️tests/🧫️fixtures/door-exterior-thermal.json").json();
  const math = create(all, { number: "BigNumber", precision: 40 });
  for (const [area, inside, outside, resistance, q] of [
    [x.referenceHostAreaM2, x.referenceHostInsideC, x.referenceHostOutsideC, x.wallResistanceM2KW, x.referenceHostConductionW],
    [x.referenceDoorAreaM2, x.referenceDoorInsideC, x.referenceDoorOutsideC, x.doorResistanceM2KW, x.referenceDoorConductionW],
  ]) {
    const expected = math.multiply(-1, math.divide(math.multiply(math.bignumber(area), math.subtract(math.bignumber(inside), math.bignumber(outside))), math.bignumber(resistance)));
    expect(Math.abs(Number(expected) - q)).toBeLessThan(0.1);
  }
});
