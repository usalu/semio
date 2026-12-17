import {plannedEdits} from "./stage-process3d-scoped-members.mjs";
import {dirname, resolve} from "node:path";

const root = resolve("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d");
const packageName = "semio-s-artifact-process-process3d-workshop-laws";
const editor = "semio-s-artifact-process-process3d-editor";
const target = "semio-s-artifact-stdio-semio";
const metadata = new Map();
const overlay=new Map(plannedEdits.map(([path,,after])=>[resolve(path),after]));
const exists=async path=>overlay.has(path)||await Bun.file(path).exists();

async function parse(path) {
    if (!metadata.has(path)) metadata.set(path, Bun.TOML.parse(overlay.get(path)??await Bun.file(path).text()));
    return metadata.get(path);
}
const workspace = await parse(resolve(root, "Cargo.toml"));
const members = new Map();
for (const path of workspace.workspace.members) {
    if (path.includes("*")) continue;
    const manifest = resolve(root, path, "Cargo.toml");
    if (await exists(manifest)) {
        const crate = (await parse(manifest)).package;
        if (crate) members.set(crate.name, manifest);
    }
}

async function dependencies(manifest, includeDev) {
    const data = await parse(manifest);
    const dir = dirname(manifest);
    const workspacePath = data.package?.workspace ? resolve(dir, data.package.workspace, "Cargo.toml") : manifest;
    const inherited = await parse(workspacePath);
    const sources = [...Object.values(data.target ?? {}), data];
    const resolved = [];
    for (const source of sources) {
        const families = [source.dependencies, source["build-dependencies"]];
        if (includeDev) families.push(source["dev-dependencies"]);
        for (const entries of families) {
            for (const [id, input] of Object.entries(entries ?? {})) {
                if (typeof input !== "object") continue;
                const origin = input.workspace ? dirname(workspacePath) : dir;
                const value = input.workspace ? inherited.workspace?.dependencies?.[id] : input;
                if (value?.path) {
                    const path = resolve(origin, value.path, "Cargo.toml");
                    if (await exists(path)) resolved.push({id: value.package ?? id, path, optional: Boolean(input.optional)});
                }
            }
        }
    }
    return resolved;
}

async function routes(name, includeRootDev) {
    const first = members.get(name);
    if (!first) throw Error("No package " + name);
    const seen = new Set([first]);
    const queue = [{path: first, chain: [name]}];
    while (queue.length) {
        const node = queue.shift();
        for (const dep of await dependencies(node.path, includeRootDev && node.path === first)) {
            const chain = [...node.chain, dep.id + (dep.optional ? " (optional)" : "")];
            if (dep.id === target) return {chain, knownLocalManifests: seen.size};
            if (seen.has(dep.path)) continue;
            seen.add(dep.path);
            queue.push({path: dep.path, chain});
        }
    }
    return {chain: null, knownLocalManifests: seen.size};
}
console.log(JSON.stringify({focused: await routes(packageName, true), broad: await routes(editor, true)}));
