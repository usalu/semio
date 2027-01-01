import { test, expect } from "bun:test";
import { all, create } from "mathjs";

test("mixed apertures place windows in the first equal host bays", async () => {
  const x = await Bun.file("✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/🧪️tests/🧫️fixtures/mixed-opening-bays.json").json();
  const math = create(all, { number: "BigNumber", precision: 40 });
  const centers = (count: number) => Array.from({length: x.hostWindowCount}, (_, index) =>
    Number(math.divide(math.multiply(math.bignumber(x.hostWidthM), math.add(math.bignumber(index), math.bignumber("0.5"))), math.bignumber(count))));
  expect(centers(x.hostWindowCount + x.hostDoorCount)).toEqual(x.windowCentersM);
  expect(centers(x.hostWindowCount)).toEqual(x.withoutDoorCentersM);
});
