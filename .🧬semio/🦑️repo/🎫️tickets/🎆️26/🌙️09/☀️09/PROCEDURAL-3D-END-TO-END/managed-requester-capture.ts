import { createHash } from "node:crypto";
import { closeSync, copyFileSync, createReadStream, existsSync, mkdirSync, openSync, readFileSync, readSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { createInterface } from "node:readline";

const base = "semio_hub_procedural_component";
type CargoRow = { reason?: string; success?: boolean; package_id?: string; manifest_path?: string; target?: { name?: string; kind?: string[] }; filenames?: string[] };

/** 🔎️ Selects only one successful managed requester artifact and its reported snapshot label. */
class CaptureRows {
  snapshots = new Set<string>();
  artifacts: string[] = [];
  finishes = 0;
  finished = false;
  push(line: string): void {
    const snapshot = /^Source snapshot sha256:([a-f0-9]{12,64})(?::|\s)/.exec(line)?.[1];
    if (snapshot) this.snapshots.add(snapshot);
    if (!line.startsWith("{")) return;
    let row: CargoRow;
    try { row = JSON.parse(line); }
    catch {
      const rustcReport = /^\{"\$message_type":"(?:diagnostic|future_incompat)",/.test(line);
      const cargoRecord = /\{"reason":"(?:compiler-artifact|build-finished)"/.test(line);
      if (rustcReport && !cargoRecord) return;
      throw Error("Malformed Cargo JSON row");
    }
    if (row.reason === "build-finished") { this.finishes++; this.finished = row.success === true; return; }
    if (row.reason !== "compiler-artifact" || row.target?.name !== base || !row.package_id?.includes("#semio-hub-procedural-component@")) return;
    if (this.finishes || !row.target.kind?.includes("cdylib")) throw Error("Unexpected requester artifact");
    const files = row.filenames?.filter(path => path.replaceAll("\\", "/").endsWith(`/wasm32-wasip2/prototype/${base}.wasm`)) ?? [];
    if (files.length !== 1) throw Error("Expected one prototype wasm32-wasip2 requester artifact");
    this.artifacts.push(files[0]!);
  }
  result(): { snapshot: string; artifact: string } {
    if (this.snapshots.size !== 1 || this.finishes !== 1 || !this.finished || this.artifacts.length !== 1) throw Error("Expected one snapshot, requester artifact and successful build-finished row");
    return { snapshot: [...this.snapshots][0]!, artifact: this.artifacts[0]! };
  }
}
export function selectManagedRequester(log: string): { snapshot: string; artifact: string } {
  if (!log.endsWith("\n")) throw Error("Build log has an incomplete final line");
  const rows = new CaptureRows();
  for (const line of log.split("\n")) rows.push(line);
  return rows.result();
}

async function digest(path: string): Promise<string> {
  const hash = createHash("sha256");
  for await (const chunk of Bun.file(path).stream()) hash.update(chunk);
  return hash.digest("hex");
}

type RawCapture = { kind: "managed-requester-raw-v1"; label: string; snapshotPrefix: string; originalArtifact: string; logSha256: string; rawSha256: string; rawBytes: number };

/** 🔐 Validates retained diagnostic metadata and the copied bytes before materialization. */
export async function verifyRetainedCapture(capture: string, label: string): Promise<RawCapture> {
  const metadata: RawCapture = JSON.parse(readFileSync(join(capture, "raw.json"), "utf8"));
  if (metadata.kind !== "managed-requester-raw-v1" || metadata.label !== label || !/^[a-f0-9]{12,64}$/.test(metadata.snapshotPrefix) || !/^[a-f0-9]{64}$/.test(metadata.logSha256) || !/^[a-f0-9]{64}$/.test(metadata.rawSha256) || !Number.isSafeInteger(metadata.rawBytes) || metadata.rawBytes <= 0 || typeof metadata.originalArtifact !== "string" || !metadata.originalArtifact.replaceAll("\\", "/").endsWith(`/wasm32-wasip2/prototype/${base}.wasm`)) throw Error("Invalid retained capture metadata");
  const raw = join(capture, `${base}.wasm`), stat = statSync(raw);
  if (!stat.isFile() || stat.size !== metadata.rawBytes || await digest(raw) !== metadata.rawSha256) throw Error("Retained Wasm does not match capture metadata");
  return metadata;
}

async function retain(logArg: string, label: string, capture: string): Promise<RawCapture> {
  const before = statSync(logArg), rows = new CaptureRows();
  if (!before.isFile() || before.size === 0) throw Error("Build log is missing or empty");
  const fd = openSync(logArg, "r"), last = Buffer.alloc(1);
  try { readSync(fd, last, 0, 1, before.size - 1); } finally { closeSync(fd); }
  if (last[0] !== 10) throw Error("Build log has an incomplete final line");
  for await (const line of createInterface({ input: createReadStream(logArg), crlfDelay: Infinity })) rows.push(line);
  const after = statSync(logArg);
  if (before.size !== after.size || before.mtimeMs !== after.mtimeMs) throw Error("Build log changed during capture");
  const selected = rows.result(), source = resolve(selected.artifact), sourceStat = statSync(source);
  if (!sourceStat.isFile() || sourceStat.size === 0) throw Error("Selected Wasm is missing or empty");
  mkdirSync(capture, { recursive: false });
  const raw = join(capture, basename(source));
  copyFileSync(source, raw);
  const sourceHash = await digest(source), rawHash = await digest(raw), finalStat = statSync(source);
  if (sourceHash !== rawHash || sourceStat.size !== finalStat.size || sourceStat.mtimeMs !== finalStat.mtimeMs) throw Error("Cargo artifact changed during capture");
  const logHash = await digest(logArg), logFinal = statSync(logArg);
  if (after.size !== logFinal.size || after.mtimeMs !== logFinal.mtimeMs) throw Error("Build log changed during verification");
  const metadata: RawCapture = { kind: "managed-requester-raw-v1", label, snapshotPrefix: selected.snapshot, originalArtifact: selected.artifact, logSha256: logHash, rawSha256: rawHash, rawBytes: sourceStat.size };
  writeFileSync(join(capture, "raw.json"), JSON.stringify(metadata) + "\n", { flag: "wx" });
  return metadata;
}

async function main(): Promise<void> {
  const args = process.argv.slice(2), resume = args[0] === "--resume", rawOnly = args[0] === "--raw-only";
  const logArg = resume ? undefined : args[rawOnly ? 1 : 0], label = args[resume ? 1 : rawOnly ? 2 : 1];
  if (!label || !/^[a-z0-9][a-z0-9-]*$/.test(label) || (!resume && !logArg) || args.length !== (resume ? 2 : rawOnly ? 3 : 2)) throw Error("Usage: managed-requester-capture.ts [--raw-only] <managed-log> <unique-label> | --resume <label>");
  const ticket = import.meta.dir, generated = join(ticket, "🗑️generated"), capture = join(generated, `managed-${label}`);
  if (existsSync(join(generated, "bridge-current", label)) || (!resume && existsSync(capture)) || (resume && existsSync(join(capture, "runtime")))) throw Error("Capture or materialization label already exists");
  const metadata = resume ? await verifyRetainedCapture(capture, label) : await retain(logArg!, label, capture);
  const raw = join(capture, `${base}.wasm`), rawHash = metadata.rawSha256;
  if (rawOnly) { console.log(JSON.stringify({ diagnostic: true, capture, raw, ...metadata, sourceWitnesses: "unverified" })); return; }
  await verifyRetainedCapture(capture, label);
  const preview = spawnSync("repo", ["tools", "exec", "--light", "bun", "--", join(ticket, "preview-procedural-component.ts"), raw, label], { cwd: process.cwd(), stdio: "inherit" });
  if (preview.status !== 0) throw Error("Diagnostic browser materialization failed");
  const module = join(generated, "bridge-current", label, "modules", "🌀️procedural");
  const cores = await Promise.all(readdirSync(module).filter(name => /^semio_hub_procedural_component\.core[0-9]*\.wasm$/.test(name)).sort().map(async name => ({ name, bytes: statSync(join(module, name)).size, sha256: await digest(join(module, name)) })));
  if (!cores.some(core => core.name === `${base}.core.wasm`) || cores.some(core => core.bytes === 0)) throw Error("Missing browser core");
  const evidence = { kind: "native-local-cargo-evidence-v1", pluginId: "procedural", packageId: "semio:procedural", profile: "prototype", target: "wasm32-wasip2", wasmSha256: rawHash, wasmBytes: metadata.rawBytes, semanticDescriptorSha256: await digest(join(module, "🛂️.descriptor.semio")), buildLog: metadata.logSha256, cores, sourceRoot: "managed-snapshot-unverified", compiledInputs: [], historical: [], historicalManifests: [], historicalManifestWitnesses: [], missing: ["canonical compiler source witness inventory", "full snapshot digest and immutable source verification"], conflicts: [], reportedSnapshotPrefix: metadata.snapshotPrefix };
  writeFileSync(join(module, "🧾️native-compiler-evidence.json"), JSON.stringify(evidence) + "\n", { flag: "wx" });
  const runtime = join(capture, "runtime");
  const install = spawnSync("repo", ["tools", "exec", "--light", "bun", "--", join(ticket, "install-local-procedural.ts"), "react", module, runtime, "--native-evidence"], { cwd: process.cwd(), stdio: "inherit" });
  if (install.status !== 0) throw Error("Diagnostic installation failed");
  console.log(JSON.stringify({ diagnostic: true, snapshotPrefix: metadata.snapshotPrefix, raw, rawSha256: rawHash, module, runtime, cores, sourceWitnesses: "unverified" }));
}

if (resolve(process.argv[1] ?? "") === fileURLToPath(import.meta.url)) await main();
