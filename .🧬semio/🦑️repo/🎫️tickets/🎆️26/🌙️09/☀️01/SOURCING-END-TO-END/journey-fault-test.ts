import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

process.argv = [process.argv[0]!, process.argv[1]!, "en"];
process.env.JOURNEY = "fault-test";
const { runJourneys, session, verdicts, out } = await import("./journey-kit.ts");
const cases: { name: string; kind: "pageerror" | "console"; text: string; pass: boolean }[] = JSON.parse(await readFile(join(import.meta.dir, "journey-fault-cases.json"), "utf8"));
let closed = false;
await runJourneys("fault-test", async (browser, language) => {
  const s = await session(browser, language);
  try {
    for (const item of cases) {
      await s.step(item.name, async () => {
        if (item.kind === "pageerror") {
          const observed = s.page.waitForEvent("pageerror");
          await s.page.evaluate(message => setTimeout(() => { throw new Error(message); }, 0), item.text);
          assert.equal((await observed).message, item.text);
        } else {
          const observed = s.page.waitForEvent("console");
          await s.page.evaluate(message => console.error(message), item.text);
          assert.equal((await observed).text(), item.text);
        }
        return {};
      });
    }
    const observed = s.page.waitForEvent("pageerror");
    await s.page.evaluate(() => setTimeout(() => { throw new Error("between steps"); }, 0));
    assert.equal((await observed).message, "between steps");
    await s.step("after gap", async () => ({}));
  } finally {
    await s.context.close();
    closed = true;
  }
  throw new Error("original journey failure");
});
assert.ok(closed);
for (const item of cases) assert.equal(verdicts.find(v => v.step === `en: ${item.name}`)?.pass, item.pass, item.name);
assert.equal(verdicts.find(v => v.step === "en: after gap")?.pass, true);
assert.match(String(verdicts.find(v => v.step === "en: journey")?.evidence.error), /original journey failure/u);
assert.ok(verdicts.some(v => v.step === "en: page errors" && !v.pass && JSON.stringify(v.evidence).includes("between steps")));
assert.deepEqual(JSON.parse(await readFile(join(out, "fault-test.json"), "utf8")), verdicts);
assert.equal(process.exitCode, 1);
verdicts.length = 0;
await runJourneys("fault-gap-test", async (browser, language) => {
  const s = await session(browser, language);
  try {
    await s.step("before gap", async () => ({}));
    const observed = s.page.waitForEvent("pageerror");
    await s.page.evaluate(() => setTimeout(() => { throw new Error("gap only"); }, 0));
    assert.equal((await observed).message, "gap only");
    await s.step("after gap", async () => ({}));
  } finally { await s.context.close(); }
});
assert.equal(verdicts.filter(v => !v.pass).length, 1);
assert.match(JSON.stringify(verdicts.find(v => !v.pass)?.evidence), /gap only/u);
assert.equal(process.exitCode, 1);
process.exitCode = 0;
