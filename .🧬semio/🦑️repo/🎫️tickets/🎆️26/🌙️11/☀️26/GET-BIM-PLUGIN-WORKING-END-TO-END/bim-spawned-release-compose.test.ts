import { expect, test } from "bun:test";
import { prepareBimSpawnedReleaseV1 } from "./bim-spawned-release-compose.ts";
import { prepareBimScheduleSuccessorV1 } from "./bim-schedule-successor-compose.ts";

test("the release retains the 144-path review and adds only the verified frozen spawned guard", async () => {
  const parent = await prepareBimScheduleSuccessorV1();
  const prepared = await prepareBimSpawnedReleaseV1();
  expect(prepared.review.changes.slice(0, 144)).toEqual(parent.review.changes);
  expect(prepared.review.changes).toHaveLength(145);
  expect(prepared.review.changes.at(-1)).toMatchObject({
    before: "dfd76a8102091e1745ab912a46287fa3ba6e86f958aa7ca5e5074737cb941baa",
    after: "3e89953ef877a791b3d9d797f8e185ae1eee4263480f2a24c5bd97117b9d222b",
    stage: "host", source: "object",
  });
  const worker = prepared.object.toString();
  expect(worker).toContain("scopedLayoutKey");
  expect(worker).toContain("scopedFocus");
  expect(() => new Bun.Transpiler({ loader: "ts" }).transformSync(worker)).not.toThrow();
});
