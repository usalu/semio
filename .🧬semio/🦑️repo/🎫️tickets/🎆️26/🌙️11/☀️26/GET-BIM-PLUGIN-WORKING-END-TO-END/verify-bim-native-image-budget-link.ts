
import {plugin} from "bun";
import {createHash} from "node:crypto";
import {lstatSync, readFileSync} from "node:fs";
import {join, resolve} from "node:path";
import {pathToFileURL} from "node:url";

const stage = join(import.meta.dir, "🗑️generated", "native-image-budget-now-source-delta");
const digest = (data: Uint8Array) => createHash("sha256").update(data).digest("hex");
const manifestPath = join(stage, "updates.json");
if (!lstatSync(manifestPath).isFile()) throw Error("Image budget manifest is unavailable");
const manifest = readFileSync(manifestPath);
if (digest(manifest) !== "7eb9579a28ed699100e60113d35a34b0e3c733f0bf9760bf86f599581ed5f7fa") {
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
if (paths.size !== 2) throw Error("Image budget repair requires both exact modules");
const loaded = new Set<string>();
plugin({name: "guarded-native-image-budget-link", setup(builder) {
    builder.onLoad({filter: /[\\/]🍎️image[\\/]🧩️shard[\\/]🟦️\.ts$/u}, ({path}) => {
        const source = paths.get(path);
        if (!source) return;
        loaded.add(path);
        return {contents: new TextDecoder("utf-8",{fatal:true}).decode(source), loader: "ts"};
    });
}});
const barrelPath = [...paths.keys()].find(path => path.includes("📦️packages"));
if (!barrelPath) throw Error("Image budget barrel is missing");
const barrel = await import(pathToFileURL(barrelPath).href);
if (typeof barrel.nativeImageBudgetNowBytesV1 !== "function" || loaded.size !== paths.size) {
    throw Error("The patched implementation and barrel did not reach the consumer link");
}
export const nativeImageBudgetProbe = {manifest: digest(manifest), observedModules: loaded.size};
if (import.meta.main) console.log(JSON.stringify(nativeImageBudgetProbe));
