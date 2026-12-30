/** 🧪 Receipt-pinned direct-entry validation, correction, and ordinary clipboard/fill journey. */
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {readFileSync, mkdirSync} from "node:fs";
import {dirname, join, resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {journeyLedger} from "./journey-ledger.mjs";

const steps = ["fixture", "rejected-draft", "rejected-export", "correct-and-commit", "list-rejected-draft", "list-rejected-export", "list-correct-and-commit", "greaterThan-rejected-draft", "greaterThan-correct-and-commit", "notBetween-rejected-draft", "notBetween-correct-and-commit", "decimal-rejected-draft", "decimal-correct-and-commit", "copy-paste-bypass", "fill-bypass", "final-export"] as const;
const args = process.argv.slice(2);
if (args.includes("--list")) { assert.equal(args.length, 1, "--list cannot be combined"); console.log(steps.join("\n")); process.exit(0); }
assert(args.every(a => a === "en" || a === "de" || a.startsWith("--url=") || a.startsWith("--receipt-sha256=") || a.startsWith("--out=")), "unknown argument");
const url = args.find(a => a.startsWith("--url="))?.slice(6) ?? "http://127.0.0.1:6290/";
const receipt = args.find(a => a.startsWith("--receipt-sha256="))?.slice("--receipt-sha256=".length) ?? "";
assert(/^[a-f0-9]{64}$/u.test(receipt), "provide --receipt-sha256=<candidate site receipt SHA-256>");
const locales = args.filter((a): a is "en" | "de" => a === "en" || a === "de");
if (!locales.length) locales.push("en", "de");
assert.equal(new Set(locales).size, locales.length, "duplicate locale");
assert(["transitional", "*"].includes(process.env.XLSX_DIALECT ?? "transitional"), "fixture requires Transitional or wildcard Base");
const here = dirname(fileURLToPath(import.meta.url));
type Entry = {address:string;invalid:string;accepted:string};
const fixture = JSON.parse(readFileSync(join(here, "validation-entry-browser.json"), "utf8")) as {
  file:string; sheet:string; invalid:string; accepted:string; list:Entry; decimal:Entry;
  comparisons:(Entry & {operator:"greaterThan"|"notBetween"})[];
  messages:Record<"en"|"de",string>;
};
const {verifyServedReceipt} = await import("./xlsx-release-receipt.ts");
const {root} = await import("./xlsx-window-model-harness.ts");
const {inBrowser, target, until} = await import("./xlsx-user-grid.ts");
target.url = url;
const python = process.env.XLSX_ORACLE_PYTHON ?? join(root, process.platform === "win32" ? ".venv/Scripts/python.exe" : ".venv/bin/python");
const outputs = args.filter(a => a.startsWith("--out="));
assert(outputs.length <= 1, "duplicate output directory");
const output = outputs[0]?.slice("--out=".length);
assert(output !== "", "provide a directory after --out=");
const out = output ? resolve(output) : join(here, "🗑️generated", "validation-entry-browser"); mkdirSync(out, {recursive:true});
const ledger = journeyLedger(join(out, "verdicts.json"), url, receipt, locales, [...steps, "receipt"]);
const verdicts = ledger.verdicts as {locale:string;step:string;status:"pass"|"fail"|"provisional";detail?:string}[];
const oracle = (mode:string, path:string) => {
  const result = spawnSync(python, ["-I", "-W", "ignore", join(here, "validation-entry-browser-oracle.py"), mode, path], {encoding:"utf8",timeout:120_000});
  assert.equal(result.status, 0, `independent ${mode} oracle: ${result.stderr.slice(0,1000)} ${result.error?.message ?? ""}`);
};
let failed = false;
await verifyServedReceipt(url, receipt);
for (const locale of locales) {
  const dir = join(out, locale); mkdirSync(dir, {recursive:true});
  let current = "fixture";
  const step = async (name:typeof steps[number], action:()=>Promise<void>) => { current=name; await action(); verdicts.push({locale,step:name,status:"pass"}); console.log(`[${locale}] PASS ${name}`); };
  try {
    const source = join(dir, "input.xlsx");
    await step("fixture", async () => { oracle("create",source); oracle("input",source); });
    await inBrowser(async j => {
      await j.open(readFileSync(source), fixture.file, fixture.sheet, {A1:"2", B1:"2", B2:"2", C1:"11", D1:"Red"});
      const cell = (address:string) => j.cell(fixture.sheet,address);
      const numeric = { address: "A1", invalid: fixture.invalid, accepted: fixture.accepted };
      const rejectDraft = async (address:string, value:string) => {
        await j.select(fixture.sheet,address);
        const input = cell(address).locator("input:not([readonly])").first();
        await input.waitFor({state:"visible",timeout:30_000});
        await input.fill(value);
        const before = (await j.s.notices()).length;
        await j.refused("validation.recoverable", async () => { await input.press("Enter"); });
        assert((await j.s.notices()).slice(before).some(text => text.includes(fixture.messages[locale])), "missing localized stop notice");
        assert(await until(30_000, async () => await input.isVisible() && await input.inputValue() === value && await input.getAttribute("aria-invalid") === "true"), "correctable draft was not retained");
        return input;
      };
      for (const [prefix, rule] of [["", numeric], ["list-", fixture.list]] as const) {
        let input = cell(rule.address).locator("input:not([readonly])").first();
        await step(`${prefix}rejected-draft`, async () => { input = await rejectDraft(rule.address, rule.invalid); });
        await step(`${prefix}rejected-export`, async () => {
          const path = join(dir,`${prefix}rejected.xlsx`);
          const saved = await j.s.download(async () => { await j.s.clickAction("saveArtifactFile"); },path,180_000);
          assert(saved.ok, "the rejected workbook did not download");
          oracle(`${prefix}rejected`,path);
          assert(await until(30_000, async () => await input.isVisible() && await input.inputValue() === rule.invalid), "saving lost the rejected draft");
        });
        await step(`${prefix}correct-and-commit`, async () => {
          await input.fill(rule.accepted);
          await input.press("Enter");
          await j.expectCells(fixture.sheet,{[rule.address]:rule.accepted},"corrected direct entry");
        });
      }
      for (const rule of fixture.comparisons) {
        let input = cell(rule.address).locator("input:not([readonly])").first();
        await step(`${rule.operator}-rejected-draft`, async () => { input = await rejectDraft(rule.address, rule.invalid); });
        await step(`${rule.operator}-correct-and-commit`, async () => {
          await input.fill(rule.accepted);
          await input.press("Enter");
          await j.expectCells(fixture.sheet, {[rule.address]:rule.accepted}, "corrected whole-number comparison");
        });
      }
      const decimal = fixture.decimal;
      let decimalInput = cell(decimal.address).locator("input:not([readonly])").first();
      await step("decimal-rejected-draft", async () => { decimalInput = await rejectDraft(decimal.address, decimal.invalid); });
      await step("decimal-correct-and-commit", async () => {
        await decimalInput.fill(decimal.accepted);
        await decimalInput.press("Enter");
        const clean = () => cell(decimal.address).evaluate(element => element.querySelector('[data-draft-dirty="true"]') === null, undefined, {timeout:1_000}).catch(() => false);
        assert(await until(30_000, clean), "decimal draft did not settle");
        await j.expectSource(fixture.sheet, decimal.address, decimal.accepted);
      });
      await step("copy-paste-bypass", async () => {
        await j.s.clearNotices(); const before = (await j.s.notices()).length; await j.select(fixture.sheet,"C1"); await j.chord("c"); await j.expectClipboard(fixture.invalid,"copy invalid source");
        await j.select(fixture.sheet,"B1"); await j.chord("v"); await j.expectCells(fixture.sheet,{B1:fixture.invalid},"copy and paste bypasses stop");
        assert(!(await j.s.notices()).slice(before).some(text => text.startsWith("validation.recoverable|")), "paste raised a stop alert");
      });
      await step("fill-bypass", async () => {
        await j.s.clearNotices(); const before = (await j.s.notices()).length; await j.select(fixture.sheet,"B1:B2"); await j.press("fillDown");
        await j.expectCells(fixture.sheet,{B2:fixture.invalid},"fill bypasses stop");
        assert(!(await j.s.notices()).slice(before).some(text => text.startsWith("validation.recoverable|")), "fill raised a stop alert");
      });
      await step("final-export", async () => {
        const path=join(dir,"final.xlsx"); const saved=await j.s.download(async()=>{await j.s.clickAction("saveArtifactFile");},path,180_000);
        assert(saved.ok,"the final workbook did not download"); oracle("final",path);
      });
      assert.deepEqual(j.s.faults.filter(fault => !fault.includes("validation.recoverable")), [], "unexpected shell fault"); await j.shot("validation-entry-complete");
    })(locale,"validation-entry",dir);
  } catch(error) {
    failed=true; verdicts.push({locale,step:current,status:"fail",detail:String(error).slice(0,1200)}); console.error(`[${locale}] FAIL ${current}: ${String(error)}`);
  } finally {
    try { await verifyServedReceipt(url,receipt); verdicts.push({locale,step:"receipt",status:"pass"}); }
    catch(error) { failed=true; verdicts.push({locale,step:"receipt",status:"fail",detail:String(error).slice(0,1200)}); }
    ledger.checkpoint();
  }
}
if (!ledger.finish()) failed=true;
if (failed) process.exitCode=1;
