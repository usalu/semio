/** 🧪️ TypeScript oracle of the native receipt format: dumps what the TS provenance encoder, Merkle tree, rows digests and leaves produce for fixed inputs into the vectors the Rust tests equal.
 * Run: node --experimental-transform-types launcher-capture-receipt-oracle.ts
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const framework = join(import.meta.dirname, "../../../../../../../🧰️framework");
const receipt = await import(join(framework, "🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts"));
const out = join(framework, "🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🧾️receipts/🧪️tests/🧫️fixtures");
mkdirSync(out, { recursive: true });

const h = (c: string) => c.repeat(64);
const message = (name: string) => ({ reason: "compiler-artifact", package_id: `path+file:///w/${name}#0.1.0`, manifest_path: `/w/${name}/Cargo.toml`, target: { name, src_path: `/w/${name}/src/lib.rs`, kind: ["lib"] }, filenames: [`/w/target/debug/lib${name}.rlib`], fresh: false });
const roots = { repository: "/w", build: "/w/target", cargoHome: "/home/u/.cargo", home: "/home/u" };
const witness = { input: { path: "/w/target/debug/build/a/out/gen.rs", kind: "file", sha256: h("4") }, symlinkTarget: null, source: "/w/a/build.rs", flag: true };
const observation = {
  version: 1, manifest: "/w/Cargo.toml", cwd: "/w", command: "check", args: ["check", "-p", "a", "--", "-Dwarnings"], buildDirectory: "/w/target", builtAtMs: 1700000000000.5, status: 0, cancelled: false,
  units: [
    { message: message("a"), observedAtMs: 1700000000001, depInfo: [{ path: "/w/target/debug/liba.d", sha256: h("1"), baseDirectory: "/w", sources: ["a/src/lib.rs", "/home/u/.cargo/registry/x y.rs"], checksums: [{ path: "a/src/lib.rs", blake3: h("2"), length: 12 }] }], inputs: [{ path: "/w/a/src/lib.rs", kind: "file", sha256: h("3") }, { path: "/w/a/src", kind: "directory", sha256: h("5") }, { path: "/w/missing.rs", kind: null, sha256: null }], artifacts: [{ path: "/w/target/debug/liba.rlib", sha256: h("6") }, { path: "/w/target/debug/liba.rmeta", sha256: null, stagedPath: "/w/stage/liba.rmeta", stagedSha256: h("7") }] },
    { message: message("b"), observedAtMs: 1700000000002, depInfo: [], inputs: [{ path: "/w/a/src/lib.rs", kind: "file", sha256: h("3") }], artifacts: [{ path: "/w/target/debug/libb.rlib", sha256: h("8") }] },
  ],
  buildScripts: [{ reason: "build-script-executed", package_id: "path+file:///w/a#0.1.0", out_dir: "/w/target/debug/build/a/out", cfgs: [], env: [["X", "ü"]] }],
  observedAtMs: 1700000000003,
  invocationInputs: [{ path: "/w/Cargo.toml", sha256: h("9") }, { path: "/w/Cargo.lock", sha256: null }],
  buildResources: [{ package_id: "path+file:///w/a#0.1.0", out_dir: "/w/target/debug/build/a/out", path: "/w/target/debug/build/a/out/resources.json", sha256: h("a"), observedAtMs: 1700000000004, resources: [witness, witness] }],
  compilerResourceRoot: "/w/target/debug/resources",
  compilerResources: [{ path: "/w/target/debug/resources/p.json", sha256: h("b"), observedAtMs: 1700000000005, producer: { manifest: "/w/a/Cargo.toml", source: "/w/a/src/lib.rs" }, caller: { manifest: "/w/b/Cargo.toml", crate: "b", source: "/w/b/src/lib.rs" }, producerUnit: 0, callerUnit: 1, resources: [witness] }],
};
const encode = (value: unknown) => receipt.encodeCargoProvenanceV1(value);
const probe = { ...observation, compilerResources: observation.compilerResources.map((row) => ({ ...row, producerUnit: observation.units[0]!.message, callerUnit: observation.units[1]!.message })) };
let encoded: string;
try { encoded = await encode(probe); } catch (error) { encoded = await encode(observation); }
const leaves = [h("c"), h("a"), h("d"), h("b"), h("e")];
const rows = [["input", "$REPO/a", "file", h("1")], ["artifact", "$BUILD/x", ""], ["input", "é", null as string | null]];
const vectors = {
  encoded,
  unitLeaves: observation.units.map((unit) => receipt.cargoUnitLeafV1(unit, roots)),
  invocationLeaf: receipt.cargoInvocationLeafV1(observation.invocationInputs, roots),
  roots,
  merkle: [0, 1, 2, 3, 4, 5].map((count) => ({ leaves: leaves.slice(0, count), root: receipt.cargoProvenanceMerkleRootV1(leaves.slice(0, count)) })),
  rowsDigest: { rows, digest: receipt.cargoProvenanceRowsDigestV1(rows) },
  paths: ["/w/target/debug/x", "/w/a/b", "/home/u/.cargo/registry/c", "/home/u/z", "/etc/hosts", "/w/target", "/w"].map((path) => ({ path, normalized: receipt.cargoProvenancePathV1(path, roots) })),
  depInfo: (() => { const text = "target/debug/liba.rlib: a/src/lib.rs /home/u/x\\ y.rs b.rs\nother: z.rs\n# checksum:blake3=" + h("a") + " file_len:12 a/src/lib.rs\n# checksum:blake3=zz file_len:1 bad.rs\n"; return { text, sources: receipt.cargoDepInfoSourcesV1(text), checksums: receipt.cargoDepInfoChecksumsV1(text) }; })(),
};
writeFileSync(join(out, "🔣️.json"), JSON.stringify(vectors, null, 1) + "\n");
console.log(encoded.length, vectors.unitLeaves);
