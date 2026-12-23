/** 🧬️ Seals a new capture as a clone of a verified one with named files taken as they are live (replaced, added or removed), with the row ledger, receipt and name a capture of that tree would have, and verifies it: `derive-capture.ts <capture> <path relative to the root>...` prints one JSON line.
 * @see ./check-from-capture.py */
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { chmodSync, copyFileSync, existsSync, mkdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { checkoutSnapshotIdV1, verifyCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const [from, ...files] = process.argv.slice(2) as [string, ...string[]];
const sha = (bytes: string | Uint8Array): string => createHash("sha256").update(bytes).digest("hex");
const base = dirname(from), stage = join(base, ".derive-" + process.pid);
execFileSync("cp", [...(process.platform === "darwin" ? ["-c"] : ["--reflink=auto"]), "-R", "-p", from, stage]);
const rows = readFileSync(join(stage, ".snapshot.rows"), "utf8").split("\n"), receipt = JSON.parse(readFileSync(join(stage, ".snapshot.json"), "utf8"));
for (const file of files) {
  const at = rows.findIndex((row) => row.startsWith("f\t" + file + "\t"));
  const target = join(stage, file), live = existsSync(file), before = at < 0 ? 0 : statSync(target).size;
  if (at < 0 && !live) throw Error(`neither in the capture nor live: ${file}`);
  if (!live) {
    rmSync(target, { force: true });
    rows.splice(at, 1);
    receipt.files -= 1;
    receipt.bytes -= before;
    continue;
  }
  const mode = at < 0 ? 0o444 : statSync(target).mode, staged = target + ".derive";
  mkdirSync(dirname(target), { recursive: true });
  copyFileSync(file, staged);
  chmodSync(staged, mode);
  renameSync(staged, target);
  receipt.bytes += statSync(target).size - before;
  if (at < 0) {
    receipt.files += 1;
    rows.push(["f", file, sha(readFileSync(target)), "-"].join("\t"));
  } else {
    const fields = rows[at]!.split("\t");
    fields[2] = sha(readFileSync(target));
    rows[at] = fields.join("\t");
  }
}
const sorted = rows.filter(Boolean).sort((left, right) => Buffer.compare(Buffer.from(left.split("\t")[1]!), Buffer.from(right.split("\t")[1]!)));
const ledger = sorted.join("\n") + "\n";
receipt.digest = sha(ledger);
for (const [name, text] of [[".snapshot.rows", ledger], [".snapshot.json", JSON.stringify(receipt) + "\n"]] as const) {
  const path = join(stage, name), mode = statSync(path).mode;
  rmSync(path, { force: true });
  writeFileSync(path, text, { mode });
}
const root = join(base, checkoutSnapshotIdV1(receipt.digest));
renameSync(stage, root);
const verified = await verifyCheckoutSnapshotV1(root, { strictLinks: true, immutableFiles: true });
if (!verified.ok || verified.extra.length !== 0 || verified.digest !== receipt.digest) throw Error(`the derived capture does not verify: ${JSON.stringify({ ok: verified.ok, extra: verified.extra.slice(0, 5), digest: verified.digest })}`);
process.stdout.write(JSON.stringify({ root, digest: receipt.digest }) + "\n");
process.exit(0);
