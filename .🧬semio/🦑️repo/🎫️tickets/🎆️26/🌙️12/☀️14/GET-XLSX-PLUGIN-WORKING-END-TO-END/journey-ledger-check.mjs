/** 🧪 Verifies that only a complete exact receipt-pinned plan can pass. */
import assert from "node:assert/strict";
import {mkdirSync, readFileSync} from "node:fs";
import {dirname, join} from "node:path";
import {fileURLToPath} from "node:url";
import {journeyLedger} from "./journey-ledger.mjs";
const dir = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", "journey-ledger-check"); mkdirSync(dir, {recursive: true});
const fixture = JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)), "journey-ledger-cases.json"), "utf8"));
const {locales, cases} = fixture;
const make = name => journeyLedger(join(dir, `${name}.json`), "http://example.test/", "a".repeat(64), locales, cases);
const good = make("good");
assert.equal(JSON.parse(readFileSync(join(dir, "good.json"))).complete, false);
for (const locale of locales) for (const step of cases) good.verdicts.push({locale, step, status: "pass"});
assert.equal(good.finish(), fixture.outcomes.complete);
for (const kind of ["missing", "duplicate", "provisional", "extra", "failure"]) {
  const ledger = make(kind);
  for (const locale of locales) for (const step of cases) ledger.verdicts.push({locale, step, status: "pass"});
  if (kind === "missing") ledger.verdicts.pop();
  if (kind === "duplicate") ledger.verdicts.push({locale: "en", step: "result", status: "pass"});
  if (kind === "provisional") ledger.verdicts[0].status = "provisional";
  if (kind === "extra") ledger.verdicts.push({locale: "fr", step: "fixture", status: "pass"});
  if (kind === "failure") ledger.verdicts.push({locale: "de", step: "receipt", status: "fail"});
  assert.equal(ledger.finish(), fixture.outcomes[kind], kind);
}
assert.throws(() => journeyLedger(join(dir, "duplicates.json"), "", "", ["en", "en"], cases));
console.log("ledger rejects incomplete, duplicate, provisional, foreign and failed plans: pass");
