import { expect, test } from "bun:test";
import { checkedCutSessionV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/📸️cut-check.ts";

const cut = {sourceRoot:"source",sourceDigest:"digest",workspaceRoot:"workspace",engineFacet:"react",sourceCutComponent:"component"};
test("cut session accepts only the same held cut", async () => {
  const expected = {sourceRoot:cut.sourceRoot,sourceDigest:cut.sourceDigest};
  let checks = 0;
  const result = await checkedCutSessionV1(async () => cut, async () => "session", expected, () => { checks++; });
  expect(result).toEqual({value:"session",sourceCutDigest:"digest"});
  expect(checks).toBe(4);
  for (const key of Object.keys(cut) as (keyof typeof cut)[]) {
    let reads = 0;
    await expect(checkedCutSessionV1(async () => ++reads === 1 ? cut : {...cut,[key]:"changed"}, async () => "session", expected, () => {})).rejects.toThrow("changed during session read");
  }
  let sessions = 0;
  await expect(checkedCutSessionV1(async () => cut, async () => {sessions++;}, {...expected,sourceDigest:"different"}, () => {})).rejects.toThrow("differs from server scope");
  expect(sessions).toBe(0);
  let calls = 0;
  await expect(checkedCutSessionV1(async () => cut, async () => "session", expected, () => {if (++calls === 3) throw Error("cancelled");})).rejects.toThrow("cancelled");
});
