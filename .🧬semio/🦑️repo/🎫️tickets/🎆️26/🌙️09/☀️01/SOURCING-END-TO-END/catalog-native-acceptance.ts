import { strict as assert } from "node:assert";
import { createHash, randomUUID } from "node:crypto";
import { appendFileSync, createReadStream } from "node:fs";
import { lstat, mkdir, readFile, realpath, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join } from "node:path";
import { admitNativeHistoryV1 } from "./catalog-native-evidence.ts";
import { readHistoryArchiveV1, stageHistoryArchiveV1 } from "./catalog-history-handoff.ts";
import { runOwnedCommand } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts";

const [managedArgument, ownerArgument, encoderArgument, expectedEncoderSha, policyArgument, ...extra] = process.argv.slice(2);
assert.ok(managedArgument && ownerArgument && encoderArgument && expectedEncoderSha && policyArgument && extra.length === 0, "Usage: catalog-native-acceptance <managed-history-dir> <owner-attempt-dir> <encoder-absolute-path> <encoder-sha256> <host-policy-absolute-path>");
assert.match(expectedEncoderSha, /^[a-f0-9]{64}$/u);
assert.ok(isAbsolute(encoderArgument) && isAbsolute(policyArgument), "Absolute encoder and policy paths required");
const generated = await realpath(join(import.meta.dir, "🗑️generated"));
const directDirectory = async (path: string) => {
  const real = await realpath(path), info = await lstat(path);
  assert.ok(info.isDirectory() && !info.isSymbolicLink() && dirname(real) === generated, "An exact direct generated attempt directory is required");
  return real;
};
const managed = await directDirectory(managedArgument), owner = await directDirectory(ownerArgument);
assert.match(managed.slice(generated.length + 1), /^managed-[0-9]+$/u);
const readJson = async (path: string) => JSON.parse(await readFile(path, "utf8"));
const completion = await readJson(join(managed, "history-complete.json"));
const readyBytes = await readFile(join(managed, "ready.json")), historyDirectory = join(managed, "journeys", "history"), historyBytes = await readFile(join(historyDirectory, "history.json"));
const ownerPid = Number((await readFile(join(owner, "owner.pid"), "utf8")).trim());
assert.equal((await readFile(join(owner, "acceptance.exit"), "utf8")).trim(), "0");
const admitted = admitNativeHistoryV1(completion, readyBytes, historyBytes, ownerPid, await readJson(join(owner, "results.json")));
const original = await readHistoryArchiveV1(admitted.rows, "en", historyDirectory);
assert.equal(original.evidence.sha256, completion.archiveSha256);
assert.equal(original.evidence.archiveFile, completion.archiveFile);
assert.deepEqual(original.evidence.uiCounts, completion.uiCounts);
const controller = new AbortController();
const stop = () => controller.abort(new Error("Native catalog acceptance cancelled"));
process.once("SIGINT", stop); process.once("SIGTERM", stop);
const fileDigest = async (path: string) => {
  const before = await lstat(path, { bigint: true });
  assert.ok(before.isFile() && !before.isSymbolicLink() && before.size > 0n && await realpath(path) === path, "A canonical regular input file is required");
  const hash = createHash("sha256");
  for await (const chunk of createReadStream(path, { signal: controller.signal })) hash.update(chunk as Buffer);
  const after = await lstat(path, { bigint: true });
  assert.ok(["dev", "ino", "size", "mtimeNs", "ctimeNs"].every(key => before[key as keyof typeof before] === after[key as keyof typeof after]), "Input changed during verification");
  return hash.digest("hex");
};
try {
  assert.equal(await fileDigest(encoderArgument), expectedEncoderSha, "Encoder SHA-256 differs");
  const policySha256 = await fileDigest(policyArgument);
  const token = randomUUID().replaceAll("-", "").slice(0, 16), output = join(generated, `native-catalog-${token}`);
  const mainName = `catalog-${token}`, baselineName = `puzzle-${token}`;
  const mainBundle = join(generated, mainName), baselineBundle = join(generated, baselineName);
  await mkdir(output, { mode: 0o700 });
  const run = async (label: string, command: string, args: string[], capture = false) => {
    controller.signal.throwIfAborted();
    console.log(`[catalog-native] ${label}`);
    const chunks: Buffer[] = []; let captured = 0;
    await runOwnedCommand(command, args, process.cwd(), `catalog-native:${label}`, 0, {
      signal: controller.signal, env: { ...process.env, SEMIO_BUILD_MODE: "release" }, input: "",
      output: { maximumBytes: 100_000_000, maximumLines: 1_000_000, stream: true },
      outputConsumer: bytes => { const data = Buffer.from(bytes); if (capture) { captured += data.length; assert.ok(captured <= 1_000_000); chunks.push(data); } appendFileSync(join(output, `${label}.log`), data); },
    });
    return Buffer.concat(chunks).toString("utf8");
  };
  await run("encode-main", encoderArgument, [mainName]);
  await run("encode-baseline", encoderArgument, ["--puzzle-genesis", baselineName]);
  const staged = await stageHistoryArchiveV1(admitted.rows, "en", historyDirectory, generated, mainBundle);
  assert.equal(staged.sha256, original.evidence.sha256);
  const common = ["./📜️script.ts", "dev", "workflow", admitted.cut];
  await run("baseline", "repo", [...common, "puzzle", "--", "--host-driver-policy", policyArgument, baselineBundle]);
  assert.equal(await fileDigest(policyArgument), policySha256, "Host policy changed between runs");
  await run("catalog", "repo", [...common, "sourcing,puzzle", "--", "--host-driver-policy", policyArgument, mainBundle]);
  assert.equal(await fileDigest(encoderArgument), expectedEncoderSha, "Encoder changed during runs");
  assert.equal(await fileDigest(policyArgument), policySha256, "Host policy changed during runs");
  assert.equal(await fileDigest(staged.destination), original.evidence.sha256, "Staged source archive changed");
  const counts = original.evidence.uiCounts.map(row => String(row.count));
  const outputText = await run("inspect", encoderArgument, ["--inspect", mainName, baselineName, ...counts], true);
  const records = outputText.trim().split(/\r?\n/u).flatMap(line => { try { return [JSON.parse(line)]; } catch { return []; } });
  assert.equal(records.length, 1, "Exactly one inspector receipt required");
  for (const key of ["headSelected", "snapshotsVerified", "catalogChildHistoryReplayed", "directCatalogEdgeVerified", "isolatedPuzzleGenesisVerified", "semanticVerified"]) assert.equal(records[0][key], true, `Inspector did not verify ${key}`);
  await writeFile(join(output, "result.json"), JSON.stringify({ version: 1, sourceCutDigest: admitted.cut, encoderSha256: expectedEncoderSha, policySha256, historySha256: completion.historySha256, archiveSha256: original.evidence.sha256, uiCounts: original.evidence.uiCounts, mainBundle, baselineBundle, inspection: records[0] }) + "\n", { flag: "wx", mode: 0o600 });
  console.log(`[catalog-native] verified ${join(output, "result.json")}`);
} finally { process.removeListener("SIGINT", stop); process.removeListener("SIGTERM", stop); }
