/** 📦 Stage the exact browser-verified candidate through the managed publisher. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { verifyReadinessMatrix } from "./readiness-plan.ts";

const [candidate, receipt, matrix, destination] = process.argv.slice(2);
assert(candidate && receipt && matrix && destination, "provide the candidate directory, receipt SHA-256, browser matrix and Pages directory");
const verify = () => verifyReadinessMatrix(JSON.parse(readFileSync(resolve(matrix), "utf8")), receipt);
const route = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts";
const args = [
  "--language=en", route, "promote", "--candidate", resolve(candidate),
  "--receipt-sha256", receipt, "--destination", resolve(destination)
];
const promote = (flags: string[]) => {
  const result = spawnSync("repo", [...args, ...flags], { stdio: "inherit" });
  if (result.error) throw result.error;
  assert(result.status === 0, `managed site promotion returned ${result.status ?? result.signal}`);
};
verify();
promote(["--dry-run"]);
verify();
promote([]);
