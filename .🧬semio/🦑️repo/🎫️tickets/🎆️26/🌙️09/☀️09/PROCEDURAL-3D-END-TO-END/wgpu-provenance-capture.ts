import { createHash } from "node:crypto";
import { copyFileSync, createReadStream, existsSync, mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { basename, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { runtimeWasmObservationAdmittedV1, runtimeWasmPublicationMatchesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🕸️runtime/🔎️verification/🕸️wasm/🟦️.ts";
import type { RuntimeWasmObservationV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🕸️runtime/🧬️schema/🟦️.ts";

/** 🔎️ Selects one current observation whose canonical publication and recorded bytes agree. */
export function selectObservation(rows: readonly unknown[], started: number, output: string, owner: string, marker: unknown, digest: (path: string) => string | undefined): RuntimeWasmObservationV1 {
  if (!Number.isSafeInteger(started) || started <= 0) throw Error("Explicit positive start time required");
  const candidates = rows.filter(runtimeWasmObservationAdmittedV1).filter(row => row.profile === "prototype" && row.builtAtMs >= started && row.observedAtMs >= row.builtAtMs && resolve(row.outputDirectory) === resolve(output) && resolve(row.owner.path) === resolve(owner));
  const matched = candidates.filter(row => runtimeWasmPublicationMatchesV1(marker, "prototype", output, row.outputs) && [row.owner, row.compiler, row.raw, ...row.outputs, ...row.transformations.flatMap(stage => [stage.tool, stage.input, ...stage.outputs])].every(file => digest(file.path) === file.sha256));
  if (matched.length !== 1) throw Error(`Expected exactly one current matching observation, found ${matched.length}`);
  return matched[0]!;
}

async function hash(path: string): Promise<string> {
  const digest = createHash("sha256");
  for await (const chunk of createReadStream(path)) digest.update(chunk);
  return digest.digest("hex");
}

async function main(): Promise<void> {
  const [laneArg, startArg, outputArg, ownerArg, label] = process.argv.slice(2);
  if (!laneArg || !startArg || !outputArg || !ownerArg || !label || !/^[a-z0-9][a-z0-9-]*$/.test(label)) throw Error("Usage: wgpu-provenance-capture.ts <lane> <start-epoch-ms> <stable-output> <expected-owner-source> <unique-label>");
  const lane = resolve(laneArg), output = resolve(outputArg), owner = resolve(ownerArg), started = Number(startArg);
  const laneRoot = resolve(process.cwd(), ".cache/b/r/m/u/l"), leaf = relative(laneRoot, lane);
  if (!leaf || leaf.startsWith("..") || leaf.includes("/") || leaf.includes("\\")) throw Error("Expected one direct compiler lane");
  const parent = join(lane, "semio-wasm-provenance"), children = readdirSync(parent, { withFileTypes: true });
  if (children.length > 4096) throw Error("Provenance directory exceeds finite scan bound");
  const rows: { path: string; receipt: unknown }[] = [];
  for (const child of children) {
    if (!child.isDirectory() || !/^[a-f0-9]{24}$/.test(child.name)) continue;
    const path = join(parent, child.name, "wasm.json");
    if (!existsSync(path)) continue;
    const stat = statSync(path);
    if (!stat.isFile() || stat.size > 4 * 1024 * 1024) throw Error("Invalid observation size");
    rows.push({ path, receipt: JSON.parse(readFileSync(path, "utf8")) });
  }
  const marker = JSON.parse(readFileSync(join(output, ".semio-artifact.json"), "utf8"));
  const candidates = rows.filter(row => runtimeWasmObservationAdmittedV1(row.receipt) && row.receipt.profile === "prototype" && row.receipt.builtAtMs >= started && row.receipt.observedAtMs >= row.receipt.builtAtMs && resolve(row.receipt.outputDirectory) === output && resolve(row.receipt.owner.path) === owner);
  const hashes = new Map<string, string>();
  for (const row of candidates) if (runtimeWasmObservationAdmittedV1(row.receipt)) {
    for (const file of [row.receipt.owner, row.receipt.compiler, row.receipt.raw, ...row.receipt.outputs, ...row.receipt.transformations.flatMap(stage => [stage.tool, stage.input, ...stage.outputs])]) {
      if (!hashes.has(file.path)) { try { hashes.set(file.path, await hash(file.path)); } catch { hashes.set(file.path, ""); } }
    }
  }
  const selected = selectObservation(rows.map(row => row.receipt), started, output, owner, marker, path => hashes.get(path));
  const row = rows.find(row => row.receipt === selected)!;
  const destination = join(import.meta.dir, "🗑️generated", `wgpu-provenance-${label}`);
  mkdirSync(destination, { recursive: false });
  const files = [selected.compiler, selected.raw, ...selected.outputs, ...selected.transformations.flatMap(stage => [stage.tool, stage.input, ...stage.outputs]), selected.owner];
  const copied = new Map<string, { source: string; file: string; sha256: string }>();
  for (const source of files) {
    if (copied.has(source.path)) continue;
    const name = `${copied.size}-${basename(source.path)}`, target = join(destination, name);
    copyFileSync(source.path, target);
    if (await hash(target) !== source.sha256 || await hash(source.path) !== source.sha256) throw Error(`Evidence changed during capture: ${source.path}`);
    copied.set(source.path, { source: source.path, file: name, sha256: source.sha256 });
  }
  if (JSON.stringify(JSON.parse(readFileSync(row.path, "utf8"))) !== JSON.stringify(selected) || JSON.stringify(JSON.parse(readFileSync(join(output, ".semio-artifact.json"), "utf8"))) !== JSON.stringify(marker)) throw Error("Observation or publication marker changed during capture");
  writeFileSync(join(destination, "wasm.json"), JSON.stringify(selected, null, 2) + "\n", { flag: "wx" });
  writeFileSync(join(destination, "marker.json"), JSON.stringify(marker, null, 2) + "\n", { flag: "wx" });
  writeFileSync(join(destination, "capture.json"), JSON.stringify({ started, capturedAtMs: Date.now(), observationPath: row.path, sourceFreshness: "not-established", files: [...copied.values()] }, null, 2) + "\n", { flag: "wx" });
  console.log(JSON.stringify({ destination, observation: row.path, builtAtMs: selected.builtAtMs, observedAtMs: selected.observedAtMs, files: copied.size, sourceFreshness: "not-established" }));
}

if (resolve(process.argv[1] ?? "") === fileURLToPath(import.meta.url)) await main();
