/** 🧰️ Verifies the reporting-registration change as one exact set of source edits. */
import {existsSync, linkSync, lstatSync, mkdtempSync, readFileSync, renameSync, rmSync, statSync, writeFileSync} from "node:fs";
import {dirname, join, relative, resolve, sep} from "node:path";
import {applyPatch, parsePatch} from "diff";
import {createRustSourceAnalysisV1, readRustSourceClosureV1, rustEmbeddedCeilingV1, rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {effectiveCargoSourceBoundaryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json" with {type:"json"};

type Entry = {path:string; preimage:string|null; postimage:string};
type Stage = {patch:string; entries:Entry[]};
type Edit = Entry & {absolute:string; before:Buffer|null; after:string};
type Manifest = {
  package: {name:string; metadata?:{semio?:{"rust-source-boundary"?:{maxSourceBytes?:number;maxSourceFiles?:number;maxActiveLines?:number}}}};
  lib: {path:string; name?:string};
  test?: {path:string; name:string}[];
};

const root = process.cwd();
const generated = join(import.meta.dir, "🗑️generated");
const base = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any";
const packages = [
  "🧬️schema/🔺️diff",
  "🧬️schema/🔺️diff/🩹️patch",
  "🧬️schema/📸️snapshot",
  "🧬️schema/🧬️mutations",
  "🧬️schema/🧬️mutations/🔋️model/🧮️simulation",
  "🧬️schema/🧬️mutations/🧳️native-singletons",
  "🧬️schema/🧬️mutations/✨️derive",
  "🧬️schema/🧬️mutations/🧪️tests/🔬️fixtures",
  "✏️editor/🕹️interaction",
  "✏️editor",
].map(path => join(base, path)).concat("✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🔋️model");

const sha = (bytes: Uint8Array | string) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
const json = (file:string) => JSON.parse(readFileSync(file, "utf8"));

function readStages(paths:string[]): Stage[] {
  const referenceDir = join(generated, "output-frequency-reference");
  const fundedDir = join(generated, "out-cadence");
  const reference = json(join(referenceDir, "stage.json")) as {files:Entry[]};
  const funded = json(join(fundedDir, "retained-pins.json")) as Record<string,{before:string;after:string}>;
  const stages = [
    {patch:join(referenceDir, "changes.patch"), entries:reference.files},
    {patch:join(fundedDir, "retained.patch"), entries:Object.entries(funded).map(([path, hash]) => ({path, preimage:hash.before, postimage:hash.after}))},
  ];
  if (paths.length % 2 !== 0 || paths.length > 4) throw Error("Provide each remaining patch and its exact pre/post JSON receipt.");
  for (let index = 0; index < paths.length; index += 2) {
    const row = json(paths[index + 1]!) as {files:Entry[]};
    stages.push({patch:paths[index]!, entries:row.files});
  }
  return stages;
}

function readEdits(stages:Stage[]): Map<string,Edit> {
  const edits = new Map<string,Edit>();
  for (const stage of stages) {
    const members = new Map(stage.entries.map(entry => [entry.path, entry]));
    if (members.size !== stage.entries.length) throw Error("A reporting stage repeats source paths");
    const patches = parsePatch(readFileSync(stage.patch, "utf8"));
    for (const file of patches) {
      const path = file.newFileName?.replace(/^b\//u, "");
      const previousPath = file.oldFileName?.replace(/^a\//u, "");
      if (!path || (previousPath !== "/dev/null" && previousPath !== path)) throw Error("A reporting stage changes a file name");
      const entry = members.get(path);
      const absolute = resolve(root, path);
      if (!entry || !absInside(absolute) || relative(root, absolute).split(sep).join("/") !== path || absolute.length > 256)
        throw Error("Unexpected reporting source path " + path);
      if (edits.has(absolute)) throw Error("Reporting stages overlap at " + path);
      const before = sourceBytes(absolute);
      if ((before === null ? null : sha(before)) !== entry.preimage) throw Error("Reporting source changed before assembly " + path);
      const after = applyPatch(before?.toString("utf8") ?? "", file, {fuzzFactor:0});
      if (after === false || sha(after) !== entry.postimage) throw Error("Reporting patch produced unexpected bytes " + path);
      edits.set(absolute, {...entry, absolute, before, after});
      members.delete(path);
    }
    if (members.size) throw Error("Missing paths from reporting stage " + stage.patch);
  }
  return edits;
}

const absInside = (path:string) => path.startsWith(root + sep);

function sourceBytes(path:string): Buffer|null {
  try {
    if (lstatSync(path).isSymbolicLink()) throw Error("Reporting source is a symbolic link " + path);
    return readFileSync(path);
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
    throw error;
  }
}

function liveHash(path:string): string|null {
  const bytes = sourceBytes(path);
  return bytes === null ? null : sha(bytes);
}

async function checkBoundaries(edits:Map<string,Edit>): Promise<void> {
  const cfg = ["target_arch=aarch64", "target_os=macos", "target_family=unix", "target_vendor=apple", "unix", "target_pointer_width=64", "proc_macro", "test", "debug_assertions", "target_endian=little", "panic=abort", ...["8","16","32","64","ptr"].map(size => "target_has_atomic=" + size)];
  const sourceAnalysis = createRustSourceAnalysisV1();
  for (const scope of packages) {
    const manifest = join(scope, "📦️packages", "🦀️rust", "Cargo.toml");
    if (!existsSync(manifest)) throw Error("Missing reporting package " + manifest);
    const parsed = Bun.TOML.parse(readFileSync(manifest,"utf8")) as Manifest;
    const directory = dirname(resolve(manifest));
    const targets = [{name:parsed.lib.name ?? parsed.package.name.replaceAll("-","_"), path:parsed.lib.path}];
    targets.push(...(parsed.test ?? []).filter(test => test.name === "model_vectors" || test.name === "aggregate_laws" || test.name === "mounted_dispatch_law"));
    for (const target of targets) {
      const inputs = await readRustSourceClosureV1([resolve(directory, target.path)], root, cfg, async source => {
        const after = edits.get(source)?.after;
        if (after !== undefined) return Buffer.from(after);
        try { return readFileSync(source); } catch { return null; }
      }, {manifestDirectory:directory, generated(){}, compilerGenerated(){}}, sourceAnalysis, false);
      const counts = rustSourceCountsV1(inputs);
      const maximum = effectiveCargoSourceBoundaryV1(policy.storage.sourceBoundary as Parameters<typeof effectiveCargoSourceBoundaryV1>[0],
        parsed.package.metadata?.semio?.["rust-source-boundary"], {manifest, packageName:parsed.package.name, target:target.name, kind:"test"});
      if (counts.bytes > maximum.maxSourceBytes || counts.files > maximum.maxSourceFiles || counts.lines > maximum.maxActiveLines ||
          counts.embedded.bytes > rustEmbeddedCeilingV1.bytes || counts.embedded.files > rustEmbeddedCeilingV1.files)
        throw Error("Reporting cut exceeds the source boundary " + JSON.stringify({target:target.name,counts,maximum}));
      console.log(JSON.stringify({target:target.name,counts}));
    }
  }
}

function installEdits(edits:Edit[]): void {
  const work = mkdtempSync(join(generated, "out-landing-"));
  const installed:Edit[] = [];
  try {
    const prepared = edits.map((edit,index) => {
      if (statSync(dirname(edit.absolute)).dev !== statSync(work).dev) throw Error("Reporting source is on another volume");
      const replacement = join(work,String(index));
      const mode = edit.preimage === null ? 0o644 : statSync(edit.absolute).mode&0o777;
      writeFileSync(replacement, edit.after, {flag:"wx",mode});
      return {edit,replacement};
    });
    for (const {edit} of prepared) if (liveHash(edit.absolute) !== edit.preimage) throw Error("Reporting source changed before publication " + edit.path);
    try {
      for (const {edit,replacement} of prepared) {
        if (liveHash(edit.absolute) !== edit.preimage) throw Error("Reporting source changed during publication " + edit.path);
        if (edit.preimage === null) linkSync(replacement, edit.absolute);
        else renameSync(replacement, edit.absolute);
        installed.push(edit);
      }
      for (const edit of installed) if (liveHash(edit.absolute) !== edit.postimage) throw Error("Reporting source changed after publication " + edit.path);
    } catch (error) {
      for (const [index, edit] of installed.reverse().entries()) {
        if (liveHash(edit.absolute) !== edit.postimage) continue;
        if (edit.before === null) {
          rmSync(edit.absolute);
          continue;
        }
        const previous = join(work, `rollback-${index}`);
        writeFileSync(previous, edit.before, {flag:"wx",mode:statSync(edit.absolute).mode&0o777});
        renameSync(previous, edit.absolute);
      }
      throw error;
    }
  } finally { rmSync(work, {recursive:true,force:true}); }
}

const args = process.argv.slice(2);
const apply = args.includes("--apply");
const paths = args.filter(arg => arg !== "--apply");
if (apply && paths.length !== 4) throw Error("Publication requires the retained row slice and the public editor transaction law.");
const stages = readStages(paths);
const edits = readEdits(stages);
await checkBoundaries(edits);
const rows = [...edits.values()];
if (apply) installEdits(rows);
const proof = rows.map(({path,preimage,postimage}) => ({path,preimage,postimage}));
if (apply) writeFileSync(join(generated, "output-frequency-mounted.json"), JSON.stringify(proof, null, 2));
console.log(JSON.stringify({mounted:apply, stages:stages.length, files:proof.length}));
