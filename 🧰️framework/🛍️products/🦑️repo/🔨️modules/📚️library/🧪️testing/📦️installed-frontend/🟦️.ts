import assert from "node:assert/strict";
import { constants } from "node:fs";
import { lstat, open } from "node:fs/promises";
import { join, resolve, dirname } from "node:path";
import { homedir } from "node:os";
import { createHash } from "node:crypto";
import { performance } from "node:perf_hooks";
import { checkResourceLeaseControl, type ResourceLeaseControl } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { canonicalMcpBinV1, resolveMcpBin } from "../../🚨️policy/🖥️cli/🟦️.ts";
import installationSchema from "../../../💻️client/🔌️mcp/📥️installation/🧬️schema/🔣️.json" with { type: "json" };
import generationSchema from "../../../💻️client/🔌️mcp/📥️installation/🧬️schema/🧬️generation.json" with { type: "json" };
import { compileJsonSchemaSubset } from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

import releaseSchema from "../../../💻️client/🔌️mcp/🔨️build/📦️release/🔣️.json" with { type: "json" };
import {verifyNativeReleaseReceiptV1} from "../../../💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs";

const installation = Object.freeze(installationSchema.$defs.Protocol.const);
const generation = generationSchema.$defs.Protocol.const;
const receiptValidator = compileJsonSchemaSubset(installationSchema.$defs.Receipt);
type Receipt = Readonly<{ version: 1; platform: "darwin" | "linux" | "win32"; digest: string; backendDigest: string | null; executable: string; directory: string; source: string; mode: "prototype" | "release" }>;
type FileProof = Readonly<{ path: string; ancestry: readonly string[]; stamp: string; digest: string; bytes: number; header: string; text?: string }>;
type Provenance = Readonly<{ receipt: FileProof; executable: FileProof; profile?: FileProof; releaseReceipt?: FileProof; backend?: FileProof; backendProfile?: FileProof; record: Receipt; dispatcher?: FileProof }>;

function physicalPath(value: string): string {
  assert.equal(resolve(value), value, "Absolute canonical path required");
  assert.ok(value.length <= installation.maximumPathLength && [...value].length <= installation.maximumPathLength && !value.includes("\0"), "Bounded canonical path required");
  return value;
}
function stamp(facts: Readonly<{ dev: number; ino: number; mode: number; nlink: number; size: number; mtimeMs: number; ctimeMs: number }>): string {
  return [facts.dev, facts.ino, facts.mode, facts.nlink, facts.size, facts.mtimeMs, facts.ctimeMs].join(":");
}
async function parents(file: string, control: ResourceLeaseControl): Promise<readonly string[]> {
  const identities: string[] = [];
  for (let directory = dirname(file);; directory = dirname(directory)) {
    checkResourceLeaseControl(control); const facts = await lstat(physicalPath(directory));
    assert.ok(facts.isDirectory() && !facts.isSymbolicLink(), "Physical installation ancestry required");
    identities.push([directory, facts.dev, facts.ino, facts.mode].join(":"));
    if (dirname(directory) === directory) return Object.freeze(identities);
  }
}
async function fileProof(file: string, maximum: number, control: ResourceLeaseControl, text = false): Promise<FileProof> {
  physicalPath(file); checkResourceLeaseControl(control); const ancestry = await parents(file, control), proofStarted = performance.now();
  const before = await lstat(file); assert.ok(before.isFile() && !before.isSymbolicLink() && before.nlink === 1 && before.size > 0 && before.size <= maximum, "Bounded physical publication required");
  const handle = await open(file, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
  try {
    assert.equal(stamp(await handle.stat()), stamp(before), "Captured publication descriptor changed");
    const hash = createHash("sha256"), buffer = Buffer.alloc(65536), chunks: Buffer[] = [];
    let offset = 0, header = "";
    while (offset < before.size) {
      checkResourceLeaseControl(control);
      const result = await handle.read(buffer, 0, Math.min(buffer.length, before.size - offset), offset);
      assert.ok(result.bytesRead > 0, "Complete publication bytes required");
      const chunk = buffer.subarray(0, result.bytesRead); if (!offset) header = chunk.subarray(0, 4).toString("hex");
      hash.update(chunk); if (text) chunks.push(Buffer.from(chunk)); offset += result.bytesRead;
      if (offset % 1048576 === 0) { await control.publish({ resource: "test:installed-frontend:provenance", mode: "shared", elapsedMs: Math.floor(performance.now() - proofStarted) }); await control.yieldContinuation(); }
    }
    assert.equal(stamp(await handle.stat()), stamp(before), "Publication descriptor changed during read");
    assert.equal(stamp(await lstat(file)), stamp(before), "Publication path changed during read");
    assert.deepEqual(await parents(file, control), ancestry, "Installation ancestry changed during read");
    checkResourceLeaseControl(control);
    return Object.freeze({ path: file, ancestry, stamp: stamp(before), digest: hash.digest("hex"), bytes: offset, header, ...(text ? { text: Buffer.concat(chunks).toString("utf8") } : {}) });
  } finally { await handle.close(); }
}
function nativeHeader(header: string, platform: Receipt["platform"]): boolean {
  return platform === "win32" ? header.startsWith("4d5a") : platform === "linux" ? header === "7f454c46" : ["cffaedfe", "cefaedfe", "feedfacf", "feedface", "cafebabe", "bebafeca", "cafebabf", "bfbafeca"].includes(header);
}
async function selectedGeneration(root: string, publicEntry: string, platform: Receipt["platform"], control: ResourceLeaseControl) {
  const markers = await Promise.all([generation.nativeDispatch, generation.pendingDispatch, generation.dispatch].map(async name => {
    const marker = join(root, name);
    const found = await lstat(marker).catch(error => { if (error.code !== "ENOENT") throw error; });
    if (!found) return;
    const marked = await fileProof(marker, generation.maximumRecordBytes, control, true), declared = JSON.parse(marked.text!);
    assert.deepEqual(compileJsonSchemaSubset(generationSchema.$defs.Dispatch, generationSchema).validate(declared), []);
    return declared;
  }));
  if (!markers.some(Boolean)) return;
  const entry = await lstat(publicEntry).catch(error => {
    if (error.code === "ENOENT") return undefined;
    throw error;
  });
  if (!entry?.isFile() || entry.isSymbolicLink()) return;
  const dispatcher = await fileProof(publicEntry, installation.maximumBinaryBytes, control);
  if (!markers.some(marker => marker?.digest === dispatcher.digest)) return;
  const receipt = await fileProof(join(root, generation.pointer), generation.maximumRecordBytes, control, true);
  const active = JSON.parse(receipt.text!);
  assert.deepEqual(compileJsonSchemaSubset(generationSchema.$defs.Activation, generationSchema).validate(active), []);
  const directory = join(root, generation.directory, active.generation);
  const selected = await fileProof(join(directory, generation.receipt), generation.maximumRecordBytes, control, true);
  const pair = JSON.parse(selected.text!);
  const release = Object.hasOwn(pair,"release");
  assert.deepEqual(compileJsonSchemaSubset(release ? generationSchema.$defs.ReleasePair : generationSchema.$defs.Pair, generationSchema).validate(pair), []);
  assert.equal(pair.platform, platform);
  const key=release?[generation.releaseDomain,platform,pair.frontend,pair.release]:[generation.domain,platform,pair.frontend,pair.backend];
  const identity = createHash("sha256").update(key.join("\0")).digest("hex");
  assert.equal(active.generation, identity);
  const executable = join(directory, platform === "win32" ? "repo.exe" : "repo");
  const record: Receipt = { version: 1, platform, digest: pair.frontend, backendDigest: pair.backend, executable, directory, source: active.source, mode: active.mode };
  return { receipt, record, dispatcher, releaseDigest:release?pair.release as string:undefined };
}

export async function captureInstalledFrontendProofV1(root: string, control: ResourceLeaseControl, environment: Readonly<Record<string, string | undefined>>): Promise<Provenance> {
  assert.ok(["darwin", "linux", "win32"].includes(process.platform), "Qualified native frontend platform required");
  assert.ok(!environment.REPO_MCP_BIN && !environment.REPO_CLI_BIN && !process.env.REPO_MCP_BIN && !process.env.REPO_CLI_BIN, "Canonical frontend profile required without binary overrides");
  const platform = process.platform as Receipt["platform"], home = homedir(), local = environment.LOCALAPPDATA;
  if (platform === "win32") assert.ok(local, "Official LOCALAPPDATA installation root required");
  const installationRoot = platform === "win32" ? join(local!, ...installation.windowsDirectory) : join(home, ...installation.unixReceiptDirectory);
  const publicDirectory = platform === "win32" ? join(installationRoot, installation.windowsPublicDirectory) : join(home, ...installation.unixDirectory);
  const publicEntry = join(publicDirectory, platform === "win32" ? "repo.exe" : "repo");
  const selected = await selectedGeneration(installationRoot, publicEntry, platform, control);
  const receipt = selected?.receipt ?? await fileProof(join(installationRoot, installation.receiptFile), 4096, control, true);
  const record = selected?.record ?? JSON.parse(receipt.text!) as Receipt;
  assert.deepEqual(receiptValidator.validate(record), [], "Closed per-user installation receipt required");
  assert.equal(record.version, 1); assert.equal(record.platform, platform); assert.match(record.digest, /^[a-f0-9]{64}$/u); assert.ok(record.mode === "prototype" || record.mode === "release");
  assert.equal(record.mode === "release", Boolean(selected?.releaseDigest), "Release activation mode requires a matching source receipt");
  assert.equal(record.mode, environment.SEMIO_BUILD_MODE, "Requested canonical frontend profile required");
  const directory = selected?.record.directory ?? (platform === "win32" ? join(installationRoot, record.digest) : publicDirectory);
  assert.equal(record.directory, directory); assert.equal(record.executable, join(directory, platform === "win32" ? "repo.exe" : "repo"));
  assert.equal(record.source, record.mode==="release"?canonicalMcpBinV1(root,record.mode):resolveMcpBin(root,record.mode));
  const executable = await fileProof(record.executable, installation.maximumBinaryBytes, control);
  assert.equal(executable.digest, record.digest);
  assert.ok(nativeHeader(executable.header, platform), "Native installed executable required");
  const releasePolicy=releaseSchema.definitions.publication.const;
  const releaseReceipt=selected?.releaseDigest?await fileProof(join(directory,releasePolicy.filename),releasePolicy.maximumReceiptBytes,control,true):undefined;
  if(releaseReceipt){
    assert.equal(releaseReceipt.digest,selected?.releaseDigest);
    verifyNativeReleaseReceiptV1(releaseReceipt.text!,platform,executable.digest,executable.bytes);
  }
  const profile=releaseReceipt?undefined:await fileProof(record.source,installation.maximumBinaryBytes,control);
  if(profile){assert.equal(profile.digest,record.digest);assert.ok(nativeHeader(profile.header,platform),"Native profile required");}
  const backendName = installation.backendName + (platform === "win32" ? ".exe" : "");
  const proof = { receipt, executable, record: Object.freeze(record), ...(profile?{profile}:{}), ...(releaseReceipt?{releaseReceipt}:{}), ...(selected ? {dispatcher: selected.dispatcher} : {}) };
  if (record.backendDigest === null) {
    await assert.rejects(lstat(join(directory, backendName)), {code:"ENOENT"});
    return Object.freeze(proof);
  }
  const backendProfile = await fileProof(join(dirname(record.source), backendName), installation.maximumBinaryBytes, control);
  const backend = await fileProof(join(directory, backendName), installation.maximumBinaryBytes, control);
  assert.equal(backendProfile.digest, record.backendDigest); assert.equal(backend.digest, record.backendDigest);
  assert.ok(nativeHeader(backendProfile.header, platform) && nativeHeader(backend.header, platform), "Native build backend required");
  return Object.freeze({ ...proof, backend, backendProfile });
}
export function assertSameInstalledFrontendProofV1(before: Provenance, after: Provenance): void {
  assert.deepEqual(after.record, before.record);
  for (const key of ["receipt", "profile", "releaseReceipt", "executable", "backend", "backendProfile", "dispatcher"] as const) assert.deepEqual(after[key], before[key], "Canonical publication changed during protocol probe");
}

