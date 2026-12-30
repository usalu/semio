import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { browserDescribeArgumentsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-describe/🟦️.ts";
import cases from "./browser-descriptor-proof.cases.json";
import { browserProducerArgumentsV1, browserProducerReceiptCommandV1, browserProducerProofV1, browserProducerRegisteredV1 } from "./browser-descriptor-proof";

const id = "20261229T120000000Z-12345-abcdef";
const argv = browserProducerArgumentsV1();
const receipt = { id, pid: 12345, command: browserProducerReceiptCommandV1, state: "finished", exitCode: 0 };
const report = { id, parentPid: 12345, argv, exitCode: 0 };

test("browser producer requires matching successful managed and child evidence", () => {
  using db = new Database(":memory:");
  const oracle = db.query<{valid:number}, [string, number | null, number]>("SELECT (?1 = 'finished' AND ?2 = 0 AND ?3 = 0) AS valid");
  for (const row of cases) {
    const valid = browserProducerProofV1(id, {...receipt, state: row.receipt, exitCode: row.exitCode}, {...report, exitCode: row.childExit});
    expect(valid).toBe(row.valid);
    expect(Number(valid)).toBe(oracle.get(row.receipt, row.exitCode, row.childExit)?.valid ?? 0);
  }
  expect(browserProducerProofV1(id, {...receipt, pid: 12346}, report)).toBe(false);
  expect(browserProducerProofV1(id, {...receipt, pid: undefined}, {...report, parentPid: undefined as unknown as number})).toBe(false);
  expect(browserProducerProofV1(id, {...receipt, command: receipt.command + " --extra"}, report)).toBe(false);
  expect(browserProducerProofV1(id, receipt, {...report, id: "other"})).toBe(false);
  expect(browserProducerProofV1(id, receipt, {...report, argv: [...argv, "--extra"]})).toBe(false);
  expect(browserProducerProofV1(id, receipt, {...report, argv: argv.slice(0, -1)})).toBe(false);
});

test("browser launcher uses the canonical release browser descriptor route", () => {
  const args = browserProducerArgumentsV1();
  expect(args.slice(0, 3)).toEqual(["repo", "dev", "browser-describe"]);
  expect(browserDescribeArgumentsV1(args.slice(3))).toEqual(["describe", ...args.slice(3, -1), "--profile", "release", "--facet", "browser", "--snapshot-sources"]);
});

test("registered placement binds the exact receipt and child argv", () => {
  const registered = browserProducerArgumentsV1(true);
  expect(registered).toEqual(argv.slice(0, -1));
  const registeredReceipt = {...receipt, command:receipt.command + " --registered"};
  const registeredReport = {...report, argv:registered};
  expect(browserProducerProofV1(id, registeredReceipt, registeredReport)).toBe(true);
  expect(browserProducerProofV1(id, registeredReceipt, report)).toBe(false);
  expect(browserProducerProofV1(id, receipt, registeredReport)).toBe(false);
  using db = new Database(":memory:");
  const oracle = db.query<{valid:number}, [string,string]>("SELECT (?1 = ?2) AS valid");
  for (const [mode, child] of [["registered", "registered"], ["registered", "repository"], ["repository", "registered"], ["repository", "repository"]]) {
    const r = mode === "registered" ? registeredReceipt : receipt;
    const p = child === "registered" ? registeredReport : report;
    expect(Number(browserProducerProofV1(id, r, p))).toBe(oracle.get(mode!, child!)?.valid);
  }
});

test("registered retained snapshot binds the exact receipt root to child argv", async () => {
  const cases = (await import("./browser-snapshot-binding.cases.json")).default;
  using db = new Database(":memory:");
  const oracle = db.query<{valid:number}, [string,string | null]>("SELECT (?1 = ?2) AS valid");
  for (const row of cases) {
    const r = {...receipt, command:receipt.command + " --registered --snapshot-root=" + row.receiptRoot};
    const p = {...report, argv:browserProducerArgumentsV1(true, row.childRoot ?? undefined)};
    expect(browserProducerProofV1(id, r, p)).toBe(row.valid);
    expect(Number(row.valid)).toBe(oracle.get(row.receiptRoot,row.childRoot)?.valid ?? 0);
  }
  const child = browserProducerArgumentsV1(true, "/tmp/cut-a");
  expect(browserDescribeArgumentsV1(child.slice(3))).toEqual(["describe", ...child.slice(3, -2), "--profile", "release", "--facet", "browser", "--snapshot-root", "/tmp/cut-a"]);
  expect(() => browserProducerArgumentsV1(false, "/tmp/cut-a")).toThrow();
  expect(() => browserProducerArgumentsV1(true, "relative")).toThrow();
});

test("follow-on placement derives from the authenticated launcher mode", () => {
  expect(browserProducerRegisteredV1(browserProducerReceiptCommandV1)).toBe(false);
  expect(browserProducerRegisteredV1(browserProducerReceiptCommandV1 + " --registered")).toBe(true);
  expect(browserProducerRegisteredV1(browserProducerReceiptCommandV1 + " --registered --snapshot-root=/tmp/cut-a")).toBe(true);
  expect(() => browserProducerRegisteredV1(browserProducerReceiptCommandV1 + " --registered --other")).toThrow();
});
