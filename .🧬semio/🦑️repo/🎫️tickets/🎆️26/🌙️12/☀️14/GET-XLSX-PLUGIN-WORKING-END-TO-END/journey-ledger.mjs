/** 📋 Tracks a receipt-pinned run without accepting stale, partial or provisional verdicts. */
import {writeFileSync} from "node:fs";
export function journeyLedger(path, url, receiptSha256, locales, cases) {
  if (!locales.length || !cases.length || new Set(locales).size !== locales.length || new Set(cases).size !== cases.length) throw new Error("journey plan must contain unique locales and cases");
  const verdicts = [];
  const run = {url, receiptSha256, locales, cases, startedAt: new Date().toISOString(), complete: false, passed: false, verdicts};
  const checkpoint = () => writeFileSync(path, `${JSON.stringify(run, null, 2)}\n`);
  checkpoint();
  const finish = () => {
    const planned = locales.flatMap(locale => cases.map(step => `${locale}\u0000${step}`));
    const observed = verdicts.filter(v => v.status === "pass").map(v => `${v.locale}\u0000${v.step}`);
    run.complete = true;
    run.passed = verdicts.every(v => v.status === "pass") && observed.length === planned.length && planned.every(key => observed.filter(value => value === key).length === 1);
    checkpoint();
    return run.passed;
  };
  return {verdicts, checkpoint, finish};
}
