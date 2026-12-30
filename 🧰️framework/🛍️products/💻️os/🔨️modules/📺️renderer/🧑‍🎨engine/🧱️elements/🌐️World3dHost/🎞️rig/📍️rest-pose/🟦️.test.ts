import { expect, test } from "bun:test";
import cases from "./🧪️cases.json";
import { worldRigRestPoseNoticeV1 } from "./🟦️.ts";

for (const row of cases) test("rig capability notice " + row.locale + " " + String(row.payload), () => {
  expect(worldRigRestPoseNoticeV1(row.payload, row.locale)).toBe(row.expected);
});
