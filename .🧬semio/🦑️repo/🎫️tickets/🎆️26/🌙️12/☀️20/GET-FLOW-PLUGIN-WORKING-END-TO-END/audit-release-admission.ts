/** 📏️ Read-only: measures every library and build-script unit of the flow release closures with the admission's own closure reader and boundary. Usage: repo <this file> <directory of *.tree> */
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";

const app = process.env.APP ?? "/private/tmp/claude-501/flowapp", trees = process.argv[2]!;
const base = app + "/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source";
const source = await import(base + "/🟦️.ts"), admission = await import(base + "/🎟️admission/🟦️.ts");
const limits = await import(app + "/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts");
const policy = (await import(app + "/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json")).default.storage.sourceBoundary;

const crates = new Map<string, { features: Set<string>; roots: Set<string> }>();
for (const file of readdirSync(trees).filter((name) => name.endsWith(".tree"))) {
  const text = readFileSync(resolve(trees, file), "utf8");
  if (!text.trim()) throw Error("Empty tree " + file);
  for (const line of text.split("\n")) {
    const [head, features = ""] = line.split("|"), path = head!.match(/\((\/[^()]*)\)/)?.[1];
    if (!path?.startsWith(app + "/")) continue;
    const key = path + "|" + features.replace(" (*)", "");
    const row = crates.get(key) ?? { features: new Set(features.replace(" (*)", "").split(",").filter(Boolean)), roots: new Set<string>() };
    row.roots.add(file.slice(0, -5));
    crates.set(key, row);
  }
}
const cfgOf = (args: string[]) => execFileSync("rustc", ["--print", "cfg", ...args], { encoding: "utf8", cwd: app }).trim().split("\n").map((line) => line.replace(/="(.*)"$/u, "=$1"));
const wasm = cfgOf(["--target", "wasm32-wasip2", "-C", "panic=abort"]).filter((line) => line !== "debug_assertions"), host = cfgOf([]);
const read = async (path: string) => { try { return statSync(path).isFile() ? new Uint8Array(readFileSync(path)) : null; } catch { return null; } };
const refusals: string[] = [], rows: { name: string; unit: string; files: number; bytes: number; lines: number; worst: number; roots: number }[] = [];
for (const [key, { features, roots }] of crates) {
  const directory = key.slice(0, key.indexOf("|")), manifest = relative(app, directory + "/Cargo.toml");
  const crate = limits.limitsReadCrateV1(app, manifest);
  if (!crate) { refusals.push(manifest + ": unreadable manifest"); continue; }
  const units = crate.entries.filter((entry: any) => entry.kind === "lib" || entry.kind === "build");
  const generator = units.some((entry: any) => entry.kind === "build");
  for (const entry of units) {
    const cfg = [...(entry.kind === "build" || entry.unitKind === "proc-macro" ? host : wasm), ...[...features].map((name) => "feature=" + name)];
    const generated = new Set<string>();
    try {
      const inputs = await source.readRustSourceClosureV1([entry.path], app, cfg, read, { manifestDirectory: dirname(resolve(app, manifest)), generated: () => undefined, compilerGenerated: generator && entry.kind === "lib" ? (path: string) => generated.add(path) : undefined });
      const { embedded, ...authored } = source.rustSourceCountsV1(inputs), observed = { ...authored, files: authored.files + generated.size };
      const boundary = admission.effectiveCargoSourceBoundaryV1(policy, crate.ownBoundary, { manifest, packageName: crate.name, target: entry.target, kind: entry.unitKind });
      if (process.env.DUMP === crate.name) for (const input of inputs) console.log(`FILE ${input.bytes} ${input.activeLines} ${input.kind} ${relative(app, resolve(app, input.path))}`);
      const excess = admission.cargoSourceBoundaryExcessV1(boundary, observed);
      const measured = `files ${observed.files}/${boundary.maxSourceFiles} bytes ${observed.bytes}/${boundary.maxSourceBytes} lines ${observed.lines}/${boundary.maxActiveLines}`;
      if (excess.length) refusals.push(`${crate.name} [${entry.kind}] ${excess.join(",")}: ${measured} (${roots.size} roots) ${manifest}`);
      if (embedded.files > source.rustEmbeddedCeilingV1.files || embedded.bytes > source.rustEmbeddedCeilingV1.bytes) refusals.push(`${crate.name} embedded ${embedded.files} ${embedded.bytes}`);
      rows.push({ name: crate.name, unit: entry.kind, ...observed, worst: Math.max(observed.files / boundary.maxSourceFiles, observed.bytes / boundary.maxSourceBytes, observed.lines / boundary.maxActiveLines), roots: roots.size });
    } catch (error) {
      refusals.push(`${crate.name} [${entry.kind}] unreadable closure: ${error instanceof Error ? error.message : String(error)} ${JSON.stringify((error as any)?.values ?? {})} ${manifest}`);
    }
  }
}
console.log(`crates ${new Set([...crates.keys()].map((key) => key.split("|")[0])).size} units ${rows.length}`);
console.log(`REFUSALS ${new Set(refusals).size}`);
for (const line of new Set(refusals)) console.log("  " + line);
console.log("NEAR (>85 %)");
for (const row of rows.filter((row) => row.worst > 0.85 && row.worst <= 1).sort((a, b) => b.worst - a.worst)) console.log(`  ${row.name} [${row.unit}] ${(row.worst * 100).toFixed(1)} % files ${row.files} bytes ${row.bytes} lines ${row.lines}`);
console.log("3D", JSON.stringify(rows.filter((row) => row.name.startsWith("semio-framework-3d"))));
