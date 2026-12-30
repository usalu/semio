import { expect, test } from "bun:test";
import { observeBrowserDocumentNameV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/📛️name/🟦️.ts";

type Rows = readonly Readonly<{ id: string; name: string }>[];
test("uses the latest named catalogue read and ignores updates after disposal", async () => {
  const reads: ((rows: Rows) => void)[] = [];
  let listener: () => void = () => {};
  let closed = false;
  const names: (string | null)[] = [];
  const stop = observeBrowserDocumentNameV1({
    list: () => new Promise(resolve => reads.push(resolve)),
    subscribe: next => { listener = next; return () => { closed = true; }; },
  }, "wfc", name => names.push(name));

  expect(reads).toHaveLength(1);
  listener();
  expect(reads).toHaveLength(2);
  reads[1]!([{ id: "wfc", name: "Latest name" }]);
  reads[0]!([{ id: "wfc", name: "Older name" }]);
  await Promise.resolve();
  expect(names).toEqual(["Latest name"]);

  listener();
  stop();
  reads[2]!([]);
  await Promise.resolve();
  expect(closed).toBe(true);
  expect(names).toEqual(["Latest name"]);
});
