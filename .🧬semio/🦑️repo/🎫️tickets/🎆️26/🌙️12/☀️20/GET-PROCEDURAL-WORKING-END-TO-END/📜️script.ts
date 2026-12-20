#!/usr/bin/env repo
import {constants, copyFileSync, existsSync, lstatSync, mkdirSync, readFileSync} from "node:fs";
import {runRepoScriptMain} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🧭️routing/🚪️entrypoint/🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts";
import {createHash} from "node:crypto";
import {dirname, join, relative, resolve, sep} from "node:path";
import {BundleScript, ScriptRouter} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {checkResourceLeaseControl} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {withRepositoryCacheStoreV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import {stageRepositoryArtifacts, withArtifactDestinationTaskV1, withArtifactScratchV1, withRepositoryArtifactDestinationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import {parseStoreReceiptV1, storeTreeDigestV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🟨️.mjs";
import {artifactFiles} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";

const framework = "🧰️framework/";
const modules = framework+"🛍️products/💻️os/🔨️modules/";
const rust = "/📦️packages/🦀️rust/";
const prefix = ".cache/b/p/m/";
const marker = ".semio-artifact.json";
const receiptSuffix = rust+".🧾️store/wasm.json";
const tool = "browser/prototype/tools/descriptor-emitter/darwin";
const emitterOwner = modules+"🔌️plugin/🖨️describe"+rust+"Cargo.toml:descriptor-emitter";
const emitterSha = "a08fcf056785213d40bf1a748718eecfe6ff3f84706a195c24e5880b40c9226c";
const browserReceipts = [
  {file: modules+"🔌️plugin/📦️packages/🟦️typescript/.🧾️store/support.json", owners: ["browser-support:preview2", "browser-support:shard"]},
  {file: modules+"♾️infinite"+rust+".🧾️store/fonts.json", owners: ["infinite:fonts"]},
  ...[framework+"🔨️modules/✍️editor", modules+"📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph", framework+"🔨️modules/🗺️surface"].map(crate =>
    ({file: crate+receiptSuffix, owners: [crate+rust+"Cargo.toml:wasm-package"]})),
];
const sha = (path: string) => createHash("sha256").update(readFileSync(path)).digest("hex");

const router = new ScriptRouter(import.meta.dir, resolve(import.meta.dir, "../../../../../../.."));
router.register("restore", class extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length > 1 || args.length === 1 && args[0] !== "browser-only") throw Error("Usage: restore [browser-only]");
    const generated = join(import.meta.dir, "🗑️generated"), clone = join(generated, "p");
    const mounted = lstatSync(clone), archive = lstatSync(join(generated, "p.dmg"));
    if (!mounted.isDirectory() || mounted.isSymbolicLink() || mounted.dev === lstatSync(generated).dev || !archive.isFile() || archive.size !== 98347443)
      throw Error("Verified incident recovery mount required");
    const control = scriptCompilerAdmissionControlV1(this.invocation, "products:recover-verified", 0);
    const selected: {relative: string; owner: string; source: string; expected?: {bytes: number; files: number; sha256: string}}[] = [];
    for (const receipt of browserReceipts) {
      const current = parseStoreReceiptV1(readFileSync(join(this.repoRoot, receipt.file), "utf8"));
      if (current.links.length || current.entries.length !== receipt.owners.length) throw Error("Unexpected recovered product receipt: "+receipt.file);
      const owners = new Set(receipt.owners);
      for (const entry of current.entries) {
        checkResourceLeaseControl(control);
        if (entry.kind !== "directory" || !entry.path.startsWith(prefix)) throw Error("Unexpected product scope");
        const relative = entry.path.slice(prefix.length), source = join(clone, relative);
        const artifact = JSON.parse(readFileSync(join(source, marker), "utf8"));
        if (artifact.version !== 1 || !owners.delete(artifact.owner)) throw Error("Unexpected recovered producer identity");
        const actual = await storeTreeDigestV1(source);
        if (actual.bytes !== entry.bytes || actual.files !== entry.files || actual.sha256 !== entry.sha256) throw Error("Recovered product content differs from original receipt");
        selected.push({relative, owner: artifact.owner, source, expected: entry});
      }
    }
    if (!args.length) {
      const source = join(clone, tool);
      const artifact = JSON.parse(readFileSync(join(source, marker), "utf8"));
      const receiptPath = join(source, "compilation/receipt.json");
      const receipt = JSON.parse(readFileSync(receiptPath, "utf8"));
      const index = JSON.parse(readFileSync(join(source, "compilation/index.json"), "utf8"));
      if (artifact.version !== 1 || artifact.owner !== emitterOwner || receipt.status !== 0 || !receipt.cwd.endsWith("/9c41bb411460") ||
          receipt.units.length !== 602 || index.receipt.sha256 !== sha(receiptPath) || sha(join(source, "semio-plugin-describe")) !== emitterSha)
        throw Error("Recovered native emitter provenance differs");
      selected.unshift({relative: tool, owner: emitterOwner, source});
    }
    await withRepositoryCacheStoreV1(this.repoRoot, "products", this.invocation, control, (store, phase) => withArtifactScratchV1({
      workspace: this.repoRoot, invocation: this.invocation, storage: store.storage, control: store.control, phaseControl: phase,
      request: {version: 1, mode: "prototype", owner: "products/verified-recovery"},
    }, token => withArtifactDestinationTaskV1(token, this.invocation, async scratch => {
      for (const [index, product] of selected.entries()) {
        checkResourceLeaseControl(scratch.control);
        if (lstatSync(clone).dev !== mounted.dev) throw Error("Recovery volume changed");
        const destination = join(store.root, product.relative);
        if (existsSync(destination)) {
          console.log("Kept existing product "+product.relative);
          continue;
        }
        const origin = artifactFiles(product.source), files = new Map<string, string>();
        if (!origin.delete(marker)) throw Error("Missing original artifact manifest");
        for (const [name, path] of origin) {
          checkResourceLeaseControl(scratch.control);
          const copy = join(scratch.directory, String(index), name);
          mkdirSync(dirname(copy), {recursive: true});
          copyFileSync(path, copy, constants.COPYFILE_EXCL);
          files.set(name, copy);
        }
        if (existsSync(destination)) {
          console.log("Kept newly published product "+product.relative);
          continue;
        }
        await withRepositoryArtifactDestinationV1({
          workspace: this.repoRoot, invocation: this.invocation, storage: store.storage, control: store.control, phaseControl: scratch.control,
          directory: destination,
        }, owner => stageRepositoryArtifacts(owner, product.owner, files, {immutable: true}));
        if (product.expected) {
          const actual = await storeTreeDigestV1(destination);
          if (actual.bytes !== product.expected.bytes || actual.files !== product.expected.files || actual.sha256 !== product.expected.sha256)
            throw Error("Restored bytes differ from the original receipt: "+product.relative);
        } else if (sha(join(destination, "semio-plugin-describe")) !== emitterSha) throw Error("Restored emitter differs");
        console.log("Restored verified product "+product.relative);
      }
    })));
  }
});
if (import.meta.main) await runRepoScriptMain(router, import.meta.url, {freshCapabilities: async argv =>
  createNativeBuildCallerCapabilitiesV1(router.repoRoot, ["./"+relative(router.repoRoot, import.meta.path).split(sep).join("/"), ...argv], "semio", process.env),
});
