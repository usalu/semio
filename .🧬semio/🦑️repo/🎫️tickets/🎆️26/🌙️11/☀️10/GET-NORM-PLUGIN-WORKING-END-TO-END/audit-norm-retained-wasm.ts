#!/usr/bin/env repo
import { createHash } from "node:crypto";
import { createReadStream, readFileSync, readdirSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { componentProvenanceFromClosureV1, invocationProvenanceLeavesV1, unitGraphIdentityV1, type CargoUnitGraphV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts";
import { decodeCargoProvenanceV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import { componentSourcesV1, componentSourceVerdictV1, liveSourceSha256V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";

const root = resolve(import.meta.dirname, "../../../../../../..");
const cache = join(root, ".cache/b/r/m");
const fileHashes = new Map<string, string | null>();
const live = (path: string) => {
  if (!fileHashes.has(path)) fileHashes.set(path, liveSourceSha256V1(root, path));
  return fileHashes.get(path)!;
};
const read = (path: string) => JSON.parse(readFileSync(path, "utf8"));

for (const run of process.argv.slice(2)) {
  if (!/^[a-z0-9]+$/i.test(run)) throw Error("Invalid native generation name");
  const generation = join(cache, "components/runs", run);
  const log = join(generation, "l");
  const provenance = join(generation, "r/provenance");
  const graph = read(join(log, "unit-graph-prototype-00.json")) as CargoUnitGraphV1;
  const passes = read(join(provenance, "leaves.json"));
  const report = read(join(provenance, "reads.json"));
  const files = readdirSync(join(generation, "w"), { withFileTypes: true }).filter(file => file.isDirectory() && !file.name.endsWith(".linked"));
  const linked = files.map(file => join(generation, "w", file.name, "component.wasm"));
  for (const rootIndex of graph.roots) {
    const component = graph.units[rootIndex]!.target.name.replaceAll("_", "-");
    const pass = Object.values(passes).find((value: any) => value.components?.[component]) as { receipt: string; components: Record<string, { root: string; sourceTreeDigest: string }> } | undefined;
    const wasm = linked.length === 1 ? linked[0] : undefined;
    const hash = createHash("sha256");
    if (wasm) for await (const chunk of createReadStream(wasm)) hash.update(chunk);
    const artifact = wasm ? { wasmBytes: statSync(wasm).size, wasmSha256: hash.digest("hex") } : {};
    if (!pass || !report.closed) {
      console.log(JSON.stringify({ run, component, ...artifact, provenanceClosed: false }));
      continue;
    }

    const observed = decodeCargoProvenanceV1(readFileSync(join(provenance, pass.receipt), "utf8"));
    const buildArgument = observed.args.find(argument => argument.startsWith("build.build-dir="));
    if (!buildArgument) throw Error(`${run}: retained Cargo command has no build directory`);
    const build = JSON.parse(buildArgument.slice("build.build-dir=".length));
    const { leaves, sources } = invocationProvenanceLeavesV1(observed, "wasm32-wasip2", { repository: root, build, cargoHome: join(cache, "cargo/home") });
    const indexes = new Set<number>(), identities = new Set<string>(), pending = [rootIndex];
    while (pending.length) {
      const index = pending.pop()!;
      if (indexes.has(index)) continue;
      indexes.add(index);
      const unit = graph.units[index]!;
      identities.add(unitGraphIdentityV1(unit));
      for (const dependency of unit.dependencies) pending.push(dependency.index);
    }
    const captured = componentProvenanceFromClosureV1(identities, leaves, sources);
    const expected = pass.components[component]!;
    if (captured.sourceTreeDigest !== expected.sourceTreeDigest || captured.root !== expected.root) throw Error(`${run}/${component}: retained identity does not reproduce`);
    const sourceRows = componentSourcesV1(captured.sources);
    const verdict = componentSourceVerdictV1(expected.sourceTreeDigest, sourceRows, live);
    console.log(JSON.stringify({ run, component, ...artifact, provenanceClosed: true, sourceRows: sourceRows.rows.length,
      sourceTreeDigest: expected.sourceTreeDigest, verdict: verdict.kind,
      changed: verdict.kind === "stale" ? verdict.changedCount : 0,
      firstChanged: verdict.kind === "stale" ? verdict.changed.slice(0, 3).map(change => change.path) : [] }));
  }
}
