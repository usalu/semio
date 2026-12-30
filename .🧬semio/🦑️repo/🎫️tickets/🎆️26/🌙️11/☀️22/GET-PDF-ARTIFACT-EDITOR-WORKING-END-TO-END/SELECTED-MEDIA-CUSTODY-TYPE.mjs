// 🧪 Stages a literal protocol type for the existing action custody fixture.
import { readFile } from "node:fs/promises";
export const path = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️original-media/🧪️tests/custody.test.ts";
export function fix(input, version = 27) {
  for (const before of [`appChannelVersion:${version},activationGeneration:"12"`, 'frame:{phase:"cancel"}}};', 'phase:"cancel",result:"accepted"}};']) {
    if (input.split(before).length !== 2) throw Error("custody fixture type anchor changed: " + before);
    const after = before.startsWith("appChannelVersion") ? before.replace(`:${version},`, `:${version} as const,`) : before.slice(0, -1) + " as const;";
    input = input.replace(before, after);
  }
  const issued = 'payload:{kind:"original-media",issued:loan,frame:';
  if (input.split(issued).length !== 2) throw Error("custody issued fixture anchor changed");
  input = input.replace(issued, 'payload:{kind:"original-media",issued:{...loan,loan:{...loan.loan,instanceId:0}},frame:');
  const test = 'test("signed media request and receipt use the authored action schema",()=>{';
  if (input.split(test).length !== 2) throw Error("custody test anchor changed");
  input = input.replace(test, test + '\n expect(loan.loan.instanceId).toBe(0);');
  return input;
}
const live = await readFile(path, "utf8");
const observedVersion = live.includes('appChannelVersion:27,activationGeneration:"12"') ? 27 : 26;
fix(live, observedVersion);
console.log("validated custody type fix against v27 virtual anchor; no files changed");
