import { readFileSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";
import { build } from "./output-frequency-reference-stage";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1, rustEmbeddedCeilingV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import { effectiveCargoSourceBoundaryV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json" with { type: "json" };

const root = process.cwd();
const base = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const manifests = ["🧬️schema/🧬️mutations/🔋️model/🧮️simulation/📦️packages/🦀️rust/Cargo.toml","🧬️schema/🧬️mutations/📦️packages/🦀️rust/Cargo.toml","🧬️schema/🧬️mutations/🧪️tests/🔬️fixtures/📦️packages/🦀️rust/Cargo.toml"];
const overlay = build();
let failed = false;
for (const rel of manifests) {
  const manifest = resolve(root, base, rel);
  const doc = Bun.TOML.parse(readFileSync(manifest, "utf8")) as any;
  for (const test of [false, true]) {
    const target = test ? ["target_arch=aarch64", "target_os=macos", "target_family=unix", "target_vendor=apple", "unix", "target_pointer_width=64", "test", "debug_assertions"]
      : ["target_arch=wasm32", "target_os=wasi", "target_env=p2", "target_family=wasm", "target_vendor=unknown", "target_pointer_width=32"];
    const cfg = [...target, "target_endian=little", "panic=abort", ...["8", "16", "32", "64", "ptr"].map(size => "target_has_atomic=" + size)];
    const inputs = await readRustSourceClosureV1([resolve(dirname(manifest), doc.lib.path)], root, cfg, async path => {
      const replacement = overlay.get(relative(root, path));
      if (replacement) return Buffer.from(replacement.after);
      try { return readFileSync(path); } catch { return null; }
    }, { manifestDirectory: dirname(manifest), generated() {}, compilerGenerated() {} }, createRustSourceAnalysisV1(), false);
    const counts = rustSourceCountsV1(inputs);
    const maximum = effectiveCargoSourceBoundaryV1(policy.storage.sourceBoundary as any, doc.package.metadata?.semio?.["rust-source-boundary"], {
      manifest: relative(root, manifest), packageName: doc.package.name, target: doc.lib.name ?? doc.package.name.replaceAll("-", "_"), kind: test ? "test" : "library"
    });
    const pass = counts.bytes <= maximum.maxSourceBytes && counts.files <= maximum.maxSourceFiles && counts.lines <= maximum.maxActiveLines
      && counts.embedded.bytes <= rustEmbeddedCeilingV1.bytes && counts.embedded.files <= rustEmbeddedCeilingV1.files;
    console.log(JSON.stringify({ package: doc.package.name, test, counts, maximum, pass }));
    failed ||= !pass;
  }
}
if (failed) process.exitCode = 1;

{
  const manifest=resolve(root,base,"🧬️schema/🧬️mutations/🧪️tests/🔬️fixtures/📦️packages/🦀️rust/Cargo.toml");
  const doc=Bun.TOML.parse(readFileSync(manifest,"utf8")) as any;
  const cfg=["target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","target_endian=little","panic=abort","test","debug_assertions",...["8","16","32","64","ptr"].map(size=>"target_has_atomic="+size)];
  for(const name of ["model_vectors","aggregate_laws"]){
    const target=doc.test.find((entry:any)=>entry.name===name);
    const inputs=await readRustSourceClosureV1([resolve(dirname(manifest),target.path)],root,cfg,async path=>{const replacement=overlay.get(relative(root,path));if(replacement)return Buffer.from(replacement.after);try{return readFileSync(path)}catch{return null}},{manifestDirectory:dirname(manifest),generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);
    const counts=rustSourceCountsV1(inputs);
    const maximum=effectiveCargoSourceBoundaryV1(policy.storage.sourceBoundary as any,doc.package.metadata?.semio?.["rust-source-boundary"],{manifest:relative(root,manifest),packageName:doc.package.name,target:name,kind:"test"});
    const pass=counts.bytes<=maximum.maxSourceBytes && counts.files<=maximum.maxSourceFiles && counts.lines<=maximum.maxActiveLines && counts.embedded.bytes<=rustEmbeddedCeilingV1.bytes && counts.embedded.files<=rustEmbeddedCeilingV1.files;
    console.log(JSON.stringify({package:doc.package.name,target:name,counts,maximum,pass}));failed ||= !pass;
  }
}
if(failed)process.exitCode=1;
