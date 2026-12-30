/** 🧪 Checks four command effects and independent openpyxl results against one identified candidate. */
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync, existsSync } from "node:fs";
import { join, resolve, relative, isAbsolute } from "node:path";
import { inBrowser, target } from "./xlsx-user-grid.ts";
import { verifyServedReceipt } from "./xlsx-release-receipt.ts";
import { validateEvidence } from "./xlsx-command-evidence-validation.ts";
import { audit } from "./site-publisher-1224/command-audit-kit.ts";
import { auditFirst, auditWorkbook } from "./site-publisher-1224/command-audit-book.ts";

const options = Object.fromEntries(process.argv.slice(2).map(arg => {
  const at = arg.indexOf("=");
  assert(at > 2 && arg.startsWith("--"), `invalid argument ${arg}`);
  return [arg.slice(2, at), arg.slice(at + 1)];
}));
assert.deepEqual(Object.keys(options).sort(), ["out", "receipt-sha256", "url"]);
const url = new URL(options.url);
assert(["http:", "https:"].includes(url.protocol) && !url.search && !url.hash && url.pathname.endsWith("/"), "url must be an HTTP(S) directory URL without query or fragment");
const out = resolve(options.out);
const generated = resolve(import.meta.dir, "🗑️generated");
const rel = relative(generated, out);
assert(rel && !rel.startsWith("..") && !isAbsolute(rel), "out must be a new directory within the ticket generated folder");
assert(!existsSync(out), "out already exists");
const python = join(process.cwd(), ".venv", process.platform === "win32" ? "Scripts" : "bin", process.platform === "win32" ? "python.exe" : "python");
process.env.XLSX_ORACLE_PYTHON ||= existsSync(python) ? python : "python3";
process.env.XLSX_DIALECT = "transitional";
process.env.XLSX_STALE_STDIO = "0";
mkdirSync(out, { recursive: true });
target.url = url.href;
const receipt = options["receipt-sha256"];
const ids = ["toggle-bold", "sort-ascending", "insert-chart", "add-worksheet"];
const resultPath = join(out, "results-r2.jsonl");
let receiptBefore = false, receiptAfter = false;
let failure = "";
try {
  await verifyServedReceipt(url.href, receipt);
  receiptBefore = true;
  await inBrowser(async j => {
    const a = audit(j, out, "command-evidence");
    await j.open(auditWorkbook(join(out, "books")), "command-evidence.xlsx", "Orders", auditFirst);
    await a.run({ id: ids[0], title: "Bold", select: "A1:F1", saved: ["o['A1'].font.b and o['F1'].font.b"] });
    await a.run({ id: ids[1], title: "Sort A to Z", select: "B2", want: { "Orders!A2": "fig" }, saved: ["o['A2'].value=='fig'"] });
    await a.run({ id: ids[2], title: "Insert Chart from Selection", select: "A1:B9", saved: ["any(p.startswith('xl/charts/') and p.endswith('.xml') for p in parts)"] });
    await a.run({ id: ids[3], title: "Add Worksheet", args: [["Worksheet name", "Added"]], saved: ["'Added' in wb.sheetnames"] });
    await a.save();
    assert.deepEqual(j.s.faults, [], "browser session reported faults");
  })("en", "command-evidence", join(out, "shots"));
  await verifyServedReceipt(url.href, receipt);
  receiptAfter = true;
  const rows = readFileSync(resultPath, "utf8").trim().split("\n").filter(Boolean).map(line => JSON.parse(line));
  const errors = validateEvidence(rows, ids);
  assert.deepEqual(errors, [], errors.join("\n"));
} catch (error) {
  failure = error instanceof Error ? error.stack ?? error.message : String(error);
} finally {
  writeFileSync(join(out, "command-evidence.json"), JSON.stringify({ url: url.href, receiptSha256: receipt, receiptBefore, receiptAfter, passed: !failure && receiptBefore && receiptAfter, failure }, null, 2) + "\n");
}
if (failure) { console.error(failure); process.exitCode = 1; }
