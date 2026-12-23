/** 🔭️ Contract: discovery verification accepts the compiler resource rows a wrapped component build records, from this build or an earlier component of its lane, and refuses every row the disk or the compiler units do not witness; Python judges the same receipt. Offline: no compiler runs.
 * @see ../🔎️verification/🟦️.ts */
import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { blake3 } from "@noble/hashes/blake3.js";
import { cargoDepInfoChecksumsV1, cargoDepInfoSourcesV1, cargoDirectoryEntriesV1, cargoInputDigestV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts";
import { encodeCargoProvenanceV1 } from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import { runtimeCargoProvenanceV1, runtimeCompilerResourceInputsV1 } from "../🔎️verification/🟦️.ts";
import fixture from "./🔣️observation-rows.json" with { type: "json" };

type Case = Readonly<{ name: string; accepted: boolean; capturedAtMs?: number; builtAtMs?: number; changeFile?: string; addFile?: string; untracked?: "capture" | "asset"; unbound?: true; operationSource?: string; finding?: string }>;
const python = Bun.which("python3") ?? Bun.which("python");
const sha = (value: string | Uint8Array): string => createHash("sha256").update(value).digest("hex");

for (const row of fixture.cases as readonly Case[]) test(row.name, async () => {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "observation-rows-")));
  try {
    const at = (path: string) => join(root, path), put = (path: string, text: string) => { mkdirSync(dirname(at(path)), { recursive: true }); writeFileSync(at(path), text); return at(path); };
    const helper = put(fixture.helper, "pub fn read() {}\n"), macroSource = put("derive/lib.rs", "// derive\n"), callerSource = put("caller/lib.rs", "// caller\n");
    const macroManifest = put("derive/Cargo.toml", "[package]\n"), callerManifest = put("caller/Cargo.toml", "[package]\n"), asset = put("inputs/asset.txt", "asset\n"), listed = at("inputs/list");
    put("inputs/list/a.rs", "a\n"); put("inputs/list/b.rs", "b\n");
    const capturedAtMs = row.capturedAtMs ?? 12, builtAtMs = row.builtAtMs ?? 10, operation = { source: row.operationSource ?? helper, line: 1 };
    const entries = cargoDirectoryEntriesV1(listed)!.map(([name, kind, symlinkTarget]) => ({ path: join(listed, name), kind, symlinkTarget }));
    const inputs = [
      { kind: "read", path: asset, bytes: 6, sha256: sha("asset\n"), callsite: { source: macroSource, line: 1 }, operation: { ...operation, name: "read" } },
      { kind: "directory", path: listed, entries, callsite: { source: macroSource, line: 1 }, operation: { ...operation, name: "read_dir" } },
    ];
    const capture = put("target/semio-compiler-resources/1-2-3/observation.json", JSON.stringify({ version: 1, kind: "compiler-resource", producer: { manifest: macroManifest, source: macroSource }, caller: { manifest: callerManifest, crate: "caller", source: callerSource }, builtAtMs: capturedAtMs, observedAtMs: capturedAtMs, completed: true, resources: inputs }));
    const unit = (name: string, kind: string, manifest: string, source: string, sources: readonly string[]) => {
      const artifact = put(`artifacts/lib${name}.rlib`, name), message = { reason: "compiler-artifact", package_id: name, manifest_path: manifest, features: [], profile: { test: false }, target: { name, src_path: source, kind: [kind] }, filenames: [artifact] };
      const text = `${artifact}: ${sources.join(" ")}\n` + sources.map((path) => { const bytes = readFileSync(path); return `# checksum:blake3=${Buffer.from(blake3(bytes)).toString("hex")} file_len:${bytes.length} ${path}\n`; }).join("");
      return { message, observedAtMs: builtAtMs + 1, depInfo: [{ path: at(`artifacts/${name}.d`), sha256: sha(text), baseDirectory: root, sources: cargoDepInfoSourcesV1(text), checksums: cargoDepInfoChecksumsV1(text) }], inputs: sources.map((path) => ({ path, kind: "file", sha256: sha(readFileSync(path)) })), artifacts: [{ path: artifact, sha256: sha(name) }] };
    };
    const producer = unit("derive", "proc-macro", macroManifest, macroSource, [macroSource, helper]);
    const caller = unit("caller", "lib", callerManifest, callerSource, [callerSource, ...row.untracked === "asset" ? [] : [asset], ...row.untracked === "capture" ? [] : [capture]]);
    const resources = [{ input: inputs[0], sha256: sha("asset\n"), bytes: 6, sourceExact: true, schemaErrors: [] }, { input: inputs[1], sha256: cargoInputDigestV1(listed).sha256, observedEntries: entries }];
    const receipt = { version: 1, manifest: at("Cargo.toml"), cwd: root, command: "cargo", args: ["build"], buildDirectory: at("target"), builtAtMs, observedAtMs: builtAtMs + 5, status: 0, cancelled: false, units: [producer, caller], buildScripts: [], buildResources: [], invocationInputs: [], compilerResourceRoot: at("target/semio-compiler-resources"),
      compilerResources: [{ path: capture, sha256: sha(readFileSync(capture)), observedAtMs: builtAtMs + 4, producer: { manifest: macroManifest, source: macroSource }, caller: { manifest: callerManifest, crate: "caller", source: callerSource }, producerUnit: producer.message, callerUnit: row.unbound ? null : caller.message, resources }] };
    const [observation] = runtimeCargoProvenanceV1(await encodeCargoProvenanceV1(receipt as any));
    if (row.changeFile) put(row.changeFile, "changed\n");
    if (row.addFile) put(row.addFile, "c\n");
    const context = { root, digest: (path: string) => cargoInputDigestV1(path).sha256 ?? undefined, read: (path: string) => { try { return readFileSync(path); } catch { return undefined; } }, entries: (path: string) => cargoDirectoryEntriesV1(path) ?? undefined };
    const evidence = runtimeCompilerResourceInputsV1(observation!, observation!.compilerResources[0]!, context);
    expect(evidence.verified, JSON.stringify(evidence.findings)).toBe(row.accepted);
    if (row.finding) expect(evidence.findings.map((found) => found.detail).join("\n")).toContain(row.finding);

    expect(python, "an independent Python is required").toBeTruthy();
    const held = (value: ReturnType<typeof unit>) => ({ name: value.message.target.name, inputs: Object.fromEntries(value.inputs.map((input) => [input.path, input.sha256])) });
    const judged = put("receipt.json", JSON.stringify({ units: [held(producer), held(caller)], rows: [{ producer: "derive", caller: row.unbound ? "none" : "caller", capture, captureSha256: receipt.compilerResources[0]!.sha256, resources: [
      { kind: "read", path: asset, sha256: sha("asset\n"), operation: operation.source },
      { kind: "directory", path: listed, entries: entries.map((entry) => [entry.path.slice(listed.length + 1), entry.kind, entry.symlinkTarget]), operation: operation.source },
    ] }] }));
    const model = spawnSync(python!, ["-I", join(import.meta.dir, "🐍️observation-rows.py"), judged], { encoding: "utf8" });
    expect(model.status, model.stderr).toBe(0);
    expect(JSON.parse(model.stdout)).toBe(row.accepted);
  } finally { rmSync(root, { recursive: true, force: true }); }
});
