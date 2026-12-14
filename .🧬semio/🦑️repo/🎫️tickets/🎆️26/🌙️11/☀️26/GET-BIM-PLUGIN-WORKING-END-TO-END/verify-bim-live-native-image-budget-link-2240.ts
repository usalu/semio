
import {plugin} from "bun";
import {createHash} from "node:crypto";
import {lstatSync, readFileSync} from "node:fs";
import {join, resolve} from "node:path";
import {pathToFileURL} from "node:url";

const stage = join(import.meta.dir, "🗑️generated", "native-image-budget-live-2240");
const digest = (data: Uint8Array) => createHash("sha256").update(data).digest("hex");
const manifestPath = join(stage, "updates.json");
if (!lstatSync(manifestPath).isFile()) throw Error("Image budget manifest is unavailable");
const manifest = readFileSync(manifestPath);
if (digest(manifest) !== "46f6f08e5cab40a0b419951ff47786245fe872a1dfc80e6ed7e46fe6063d57d4") {
    throw Error("Image budget manifest changed");
}
const entries: [string, string, string, string][] = JSON.parse(manifest.toString("utf8"));
const paths = new Map<string, Uint8Array>();
export const nativeImageBuildFiles: {relative: string; base: string; digest: string; object: string}[] = [];
for (const [path, live, before, after] of entries) {
    if (path.split("/").some(segment => !segment || segment === "." || segment === "..") || live !== before) {
        throw Error("Unexpected image budget preimage");
    }
    const source = resolve(path);
    const object = join(stage, "objects", after);
    if (!lstatSync(source).isFile() || !lstatSync(object).isFile() || digest(readFileSync(source)) !== live) {
        throw Error("Image budget loaded source changed");
    }
    const bytes = readFileSync(object);
    if (digest(bytes) !== after) throw Error("Image budget staged object changed");
    paths.set(source, bytes);
    nativeImageBuildFiles.push({relative: path, base: live, digest: after, object});
}
if (paths.size !== 5) throw Error("Image budget link requires the exact shard, statfs, and image program inputs");
const loaded = new Set<string>();
const meta = new Set([36, 40, 41, 42, 43, 46, 63, 91, 92, 93, 94, 123, 124, 125]);
const escape = (path: string) => Array.from(path, char => meta.has(char.codePointAt(0)!) ? String.fromCharCode(92) + char : char).join("");
const pinnedModules = new RegExp("^(?:" + [...paths.keys()].map(escape).join("|") + ")$", "u");
plugin({name: "guarded-native-image-budget-link", setup(builder) {
    builder.onLoad({filter: pinnedModules}, ({path}) => {
        const source = paths.get(path);
        if (!source) return;
        loaded.add(path);
        return {contents: new TextDecoder("utf-8",{fatal:true}).decode(source), loader: "ts"};
    });
}});
const barrelPath = [...paths.keys()].find(path => path === resolve("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts"));
if (!barrelPath) throw Error("Image budget barrel is missing");
const barrel = await import(pathToFileURL(barrelPath).href);
const platformPath = [...paths.keys()].find(path => path.endsWith("📐️statfs/🟦️.ts"));
if (!platformPath) throw Error("Native platform statfs module is missing");
const platform = await import(pathToFileURL(platformPath).href);
const programPath = [...paths.keys()].find(path => path.endsWith("🛠️hdiutil/🟦️.ts"));
if (!programPath) throw Error("Disk image program module is unavailable");
const image = await import(pathToFileURL(programPath).href);
if(image.nativeImageProgramV1("disk-image-utility")!=="/usr/bin/hdiutil")throw Error("Wrong disk image program");
for (const id of ["other","constructor","toString","__proto__"]) {
 let refused=false;
 try { image.nativeImageProgramV1(id); } catch { refused=true; }
 if(!refused)throw Error("Unknown disk image program accepted "+id);
}
const stat = platform.nativeStatfsSyncV1(process.cwd());
if (!Number.isFinite(stat.blocks * stat.bsize) || stat.blocks * stat.bsize <= 0 || barrel.nativeImageVolumeBytesV1(process.cwd()) !== stat.blocks * stat.bsize) {
    throw Error("Image volume did not use the linked platform storage contract");
}
if (typeof barrel.nativeImageBudgetNowBytesV1 !== "function" || loaded.size !== paths.size) {
    throw Error("The patched implementation and barrel did not reach the consumer link");
}
const GiB = 2 ** 30;
const capacity = barrel.nativeImageBudgetBytesV1(1024 * GiB, 16 * GiB);
const tight = barrel.nativeImageBudgetNowBytesV1(1024 * GiB, {ramBytes: 16 * GiB, allocatedBytes: 0, hostFreeBytes: 0});
const ample = barrel.nativeImageBudgetNowBytesV1(1024 * GiB, {ramBytes: 16 * GiB, allocatedBytes: 0, hostFreeBytes: 1024 * GiB});
const unknown = barrel.nativeImageBudgetNowBytesV1(undefined, {ramBytes: 16 * GiB, allocatedBytes: 0, hostFreeBytes: 0});
const unknownCap = barrel.nativeImageBudgetBytesV1(undefined, 16 * GiB);
const invalid = barrel.nativeImageBudgetNowBytesV1(0, {ramBytes: 16 * GiB, allocatedBytes: 0, hostFreeBytes: 0});
if (![capacity, tight, ample, unknown, unknownCap, invalid].every(Number.isFinite) || !(0 < tight && tight < capacity && ample === capacity && 0 < unknown && unknown < unknownCap && invalid === barrel.nativeImageBudgetBytesV1(0, 16 * GiB))) {
    throw Error("Coordinator image budget behavior did not satisfy the existing volume bounds");
}
export const nativeImageBudgetProbe = {manifest: digest(manifest), observedModules: loaded.size};
if (import.meta.main) console.log(JSON.stringify(nativeImageBudgetProbe));
