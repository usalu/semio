import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const workspace = process.cwd();
const runId = process.argv[2] ?? "";
if (!/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(runId)) throw Error("A repository run ID is required");

const project = "@semio-tech/framework-os-dev";
const target = "build-trinity-rewriting-react";
const runDirectory = join(workspace, ".cache", "f", "runs", runId);
const record = JSON.parse(await readFile(join(runDirectory, "run.json"), "utf8"));
if (record.id !== runId || record.exitCode !== 0 || record.state !== "finished" || !record.command?.startsWith(`repo run ${project}:${target}:release `)) {
  throw Error("The requested Rewriting release run has not completed successfully");
}

const log = await readFile(join(runDirectory, "output.log"), "utf8");
const captured = /^Source snapshot (sha256:[a-f0-9]{64}) is recorded for @semio-tech\/framework-os-dev:build-trinity-rewriting-react:release;/mu.exec(log)?.[1];
const reused = /^Reusing the source snapshot (sha256:[a-f0-9]{64}) of lane [^\r\n]+ without capturing again:/mu.exec(log)?.[1];
const requested = /(?:^| )--snapshot=(sha256:[a-f0-9]{64})(?= |$)/u.exec(record.command)?.[1];
const source = captured ?? reused;
if (!source || (captured && reused && captured !== reused) || (requested && requested !== source) || !log.includes(`Result is bound to source snapshot ${source.slice(0, 19)} (root).`)) {
  throw Error("The successful run lacks its selected snapshot receipt");
}

if (!/^Published 1 files of the declared outputs from the snapshot to the live tree \(\d+ stale files removed\)\.$/mu.test(log)) {
  throw Error("The successful run lacks its declared output publication");
}

const verified = log.match(/^The [1-9]\d* files this command used are unchanged on the live tree: the result holds for it\.$/gmu);
const rejected = /^(?:\d+ of the \d+ files this command used changed on the live tree|The command was cancelled: its result is not compared with the live tree\.|Could not verify the command result against the live checkout)/mu;
if (verified?.length !== 1 || rejected.test(log)) {
  throw Error("The release snapshot lacks a valid live-source verdict");
}

const output = join(workspace, ".cache", "b", "p", "m", "vite", "release", "5f12edf581e3d812", "out");
const receiptPath = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/.🧾️store/build-trinity-rewriting-react.json");
const { parseStoreReceiptV1, verifyStoreReceiptV1 } = await import(resolve(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🟨️.mjs"));
const receipt = parseStoreReceiptV1(await readFile(receiptPath, "utf8"));
const entry = receipt.entries.find((row: { kind: string; path: string }) => row.kind === "directory" && resolve(workspace, row.path) === output);
if (receipt.project !== project || receipt.target !== target || !entry) throw Error("The release task receipt does not identify the expected Vite output");

const verification = await verifyStoreReceiptV1(workspace, receipt, "digest");
if (verification.state !== "valid") throw Error(`The release task receipt failed verification: ${JSON.stringify(verification.findings)}`);
console.log(JSON.stringify({ runId, source, output, receipt: receiptPath, files: entry.files, bytes: entry.bytes, sha256: entry.sha256 }));
