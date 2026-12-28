import { readFileSync, writeFileSync, existsSync } from "node:fs";
import { parsePatch, applyPatch, createPatch, createTwoFilesPatch } from "diff";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const dir = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
const direct = process.argv.includes("--direct");
const names = direct ? ["dsl-pair-receiving.patch", "brep-receiver.patch", "brep-labels.patch", "brep-ring-census.patch", "brep-ring-incremental.patch", "brep-direct-glb.patch", "brep-inline-carrier.patch", "brep-pack-compaction.patch", "brep-producer-test.patch", "brep-picker-and-page-receive.patch", "brep-glb-boundary.patch"] : ["dsl-pair-receiving.patch", "brep-receiver.patch", "arena-fresh-insert.patch", "brep-labels.patch", "brep-vertices.patch", "brep-line-range.patch", "brep-ring-census.patch", "brep-assembly.patch", "brep-ring-edges.patch"];
const original = new Map(), current = new Map();
const hubParent = "✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🦀️.rs";
const hubTests = "✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🧪️tests/🦀️.rs";
const hubManifest = "✏️s/🔌️plugins/🧱️block/🌉️hubs/📦️packages/🦀️rust/Cargo.toml";
const anchor = '#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]';
const moduleByPatch = new Map([
  ["brep-labels.patch", '#[path = "🏷️labels/🦀️.rs"]\npub mod bounded_labels;\n\n'],
  ["brep-vertices.patch", '#[path = "📍️vertices/🦀️.rs"]\nmod bounded_vertices;\n\n'],
  ["brep-line-range.patch", '#[path = "📏️line-range/🦀️.rs"]\nmod bounded_line_range;\n\n'],
  ["brep-ring-census.patch", '#[path = "🔁️ring-census/🦀️.rs"]\nmod bounded_ring_census;\n\n'],
  ["brep-assembly.patch", '#[path = "🧩️assembly/🦀️.rs"]\nmod bounded_assembly;\n\n'],
  ["brep-ring-edges.patch", '#[path = "🔗️ring-edges/🦀️.rs"]\nmod bounded_ring_edges;\n\n'],
  ["brep-direct-glb.patch", '#[path = "🔺️direct-glb/🦀️.rs"]\nmod bounded_direct_glb;\n\n']
]);
for (const name of names) {
  for (const patch of parsePatch(readFileSync(join(dir, name), "utf8"))) {
    const path = patch.newFileName === "/dev/null" ? patch.oldFileName : patch.newFileName;
    if (!original.has(path)) {
      if (patch.oldFileName === "/dev/null" && existsSync(path)) throw Error(`new path exists: ${path}`);
      const contents = existsSync(path) ? readFileSync(path, "utf8") : "";
      original.set(path, contents); current.set(path, contents);
    }
    const baseline = original.get(path), previous = current.get(path);
    if (name === "brep-glb-transfer.patch" || name === "brep-ring-incremental.patch") {
      const owner = name === "brep-glb-transfer.patch" ? "🔺️direct-glb/🦀️.rs" : "🔁️ring-census/🦀️.rs";
      if (existsSync(path) || !previous || path !== `${hubParent.slice(0, -"🦀️.rs".length)}${owner}`) throw Error(`${name} requires its staged owner`);
      const after = applyPatch(previous, patch, { fuzzFactor: 0 });
      if (after === false) throw Error(`${name} no longer matches its staged owner`);
      current.set(path, after);
      continue;
    }
    const standalone = applyPatch(baseline, patch, { fuzzFactor: 0 });
    if (standalone === false) throw Error(`${name}: patch no longer applies to live ${path}`);
    let after;
    if (path === hubParent && name === "brep-pack-alias.patch") {
      const old = "use semio_framework_pack::snapshot::ArtifactPack;", replacement = "use crate::pack::snapshot::ArtifactPack;";
      if (baseline.split(old).length !== 3 || previous.split(old).length !== 3 || standalone !== baseline.replaceAll(old, replacement) || previous.includes(replacement)) throw Error("unexpected optional BRep pack alias change");
      after = previous.replaceAll(old, replacement);
    } else if (path === hubParent && name === "brep-pack-compaction.patch") {
      const marker = '#[path = "📏️inline-budget/🦀️.rs"]', addition = '#[path = "📦️pack-compaction/🦀️.rs"]\npub mod pack_compaction;\n\n';
      if (baseline.split(marker).length !== 2 || standalone !== baseline.replace(marker, addition + marker) || previous.split(marker).length !== 2 || previous.includes(addition)) throw Error("unexpected Pack compaction mount");
      after = previous.replace(marker, addition + marker);
    } else if (path === hubParent && moduleByPatch.has(name)) {
      const addition = moduleByPatch.get(name);
      if (baseline.split(anchor).length !== 2 || standalone !== baseline.replace(anchor, addition + anchor) || previous.split(anchor).length !== 2 || previous.includes(addition)) throw Error(`${name}: unexpected module change`);
      after = previous.replace(anchor, addition + anchor);
    } else if (path === hubTests && (moduleByPatch.has(name) || name === "brep-inline-carrier.patch" || name === "brep-producer-test.patch")) {
      if (!standalone.startsWith(baseline) || standalone.length === baseline.length) throw Error(`${name}: test change is not a pure append`);
      after = previous + standalone.slice(baseline.length);
    } else if (path === hubManifest && name === "brep-line-range.patch") {
      const feature = '"dep:semio-framework-3d-brep-vector"';
      const line = standalone.split("\n").find(x => x.startsWith("semio-framework-3d-brep-vector = "));
      if (!line || !previous.split("\n").includes(line) || !previous.split("\n").find(x => x.startsWith("brep = ["))?.includes(feature)) throw Error("line-range vector dependency is not already identical");
      const expected = baseline.replace('brep = ["dep:semio-os-channel"', `brep = [${feature}, "dep:semio-os-channel"`).replace('[dependencies]\n', `[dependencies]\n${line}\n`);
      if (standalone !== expected) throw Error("line-range manifest includes unexpected edits");
      after = previous;
    } else if (path === hubManifest && name === "brep-ring-edges.patch") {
      const feature = '"dep:semio-framework-3d-brep-curve"';
      const line = standalone.split("\n").find(x => x.startsWith("semio-framework-3d-brep-curve = "));
      if (!line || previous.includes(line) || previous.split("\n").find(x => x.startsWith("brep = ["))?.includes(feature)) throw Error("curve dependency already exists or is inconsistent");
      const expected = baseline.replace('brep = ["dep:semio-os-channel"', `brep = [${feature}, "dep:semio-os-channel"`).replace('[dependencies]\n', `[dependencies]\n${line}\n`);
      if (standalone !== expected || previous.split('[dependencies]\n').length !== 2 || previous.split('brep = [').length !== 2) throw Error("ring-edge manifest includes unexpected edits");
      after = previous.replace('brep = [', `brep = [${feature}, `).replace('[dependencies]\n', `[dependencies]\n${line}\n`);
    } else {
      after = applyPatch(previous, patch, { fuzzFactor: 0 });
      if (after === false) throw Error(`${name}: conflict at ${path}`);
    }
    current.set(path, after);
  }
}
let merged = "";
for (const [path, before] of original) {
  const after = current.get(path);
  if (before === after) continue;
  merged += existsSync(path) ? createPatch(path, before, after, "live", "proposed") : createTwoFilesPatch("/dev/null", path, "", after, "live", "proposed");
}
const output = join(dir, direct ? "brep-direct-ingress-stack.patch" : "brep-ingress-stack.patch");
writeFileSync(output, merged);
console.log(`staged ${output}; ${names.length} drafts, ${original.size} owned paths`);
