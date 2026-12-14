import {createHash} from "node:crypto";
import {existsSync, lstatSync, mkdirSync, readFileSync, writeFileSync} from "node:fs";
import {join, relative} from "node:path";

const [indexName, indexDigest, stageName, preservation] = Bun.argv.slice(2);
const safeName = name => typeof name === "string" && /^[a-z0-9][a-z0-9._-]*$/u.test(name);
const safeDigest = digest => typeof digest === "string" && /^[a-f0-9]{64}$/u.test(digest);
if (![indexName, stageName, preservation].every(safeName) || !safeDigest(indexDigest)) {
    throw Error("Provide verified index, digest, stage name and preimage archive");
}
const generated = join(import.meta.dir, "🗑️generated");
const digest = value => createHash("sha256").update(value).digest("hex");
const verify = (file, expected) => {
    const value = readFileSync(file);
    if (digest(value) !== expected) throw Error("Unexpected content " + file);
    return value;
};
const getJson = (file, expected) => JSON.parse(verify(file, expected));
const paths = new Map();
const update = (file, live, before, after, source) => {
    if (file.split("/").some(part => part === "" || part === "." || part === "..") || file.includes("\\") || file.includes(":")) {
        throw Error("Unsafe stage path " + file);
    }
    const previous = paths.get(file);
    if (previous ? previous.live !== live || previous.after !== before : live !== null || before !== null) {
        throw Error("Unexpected predecessor " + file);
    }
    paths.set(file, {live, after, source});
};
const index = getJson(join(generated, indexName), indexDigest);
const [parentName, parentDigest] = index.parent;
const parent = join(generated, parentName);
for (const [file, live, after] of getJson(join(parent, "inventory.json"), parentDigest)) {
    if (paths.has(file)) throw Error("Repeated parent " + file);
    paths.set(file, {live, after, source:join(parent, "objects", after)});
}
for (const [name, manifest] of index.deltas) {
    const stage = join(generated, name);
    const updates = getJson(join(stage, "updates.json"), manifest);
    const supplemental = join(stage, "preimages.json");
    if (existsSync(supplemental)) {
        for (const [file, live] of JSON.parse(readFileSync(supplemental))) {
            if (paths.has(file) || !updates.some(([path, anchor, before]) => path === file && anchor === live && before === live)) {
                throw Error("Unbound supplemental path " + file);
            }
            const source = join(stage, "objects", live);
            verify(source, live);
            paths.set(file, {live, after:live, source});
        }
    }
    for (const [file, live, previous, after] of updates) {
        update(file, live, previous, after, join(stage, "objects", after));
    }
}
const archive = join(generated, preservation);
const retained = new Map(JSON.parse(readFileSync(join(archive,"preimages.json"))).map(row => [row.path, row.sha256]));
const accepted = new Map();
const observed = file => {
    const st = lstatSync(file, {throwIfNoEntry:false});
    if (st && !st.isFile()) throw Error("Live path is not a regular file " + file);
    return st ? digest(readFileSync(file)) : null;
};
for (const [file, row] of paths) {
    const live = observed(file);
    if (live !== row.live) {
        if (live === null || retained.get(file) !== live) throw Error("Unarchived live change " + file);
        verify(join(archive,"objects",live), live);
        accepted.set(file, live);
    }
    verify(row.source, row.after);
}
const stage = join(generated, stageName);
if (existsSync(stage)) throw Error("Stage already exists");
const objects = join(stage, "objects");
if (join(objects, "0".repeat(64)).length > 256) throw Error("Content-addressed stage exceeds the supported path length");
for (const [file, row] of paths) {
    if (observed(file) !== (accepted.get(file) ?? row.live)) throw Error("Live input moved during validation " + file);
}
mkdirSync(stage);
mkdirSync(objects);
const written = new Set();
const inventory = [];
for (const [file, row] of paths) {
    const live = accepted.get(file) ?? row.live;
    if (!written.has(row.after)) {
        writeFileSync(join(objects, row.after), verify(row.source, row.after), {flag:"wx"});
        written.add(row.after);
    }
    inventory.push([file, live, row.after, "bim-verified"]);
}
inventory.sort(([a],[b]) => a < b ? -1 : a > b ? 1 : 0);
const bytes = JSON.stringify(inventory) + "\n";
writeFileSync(join(stage, "stage.json"), JSON.stringify({
    version:1,id:stageName,lane:"agent",title:"Verified BIM Native Compile Inputs",
    bases:Object.fromEntries(inventory.map(([file, live]) => [file, live])),deletes:[],
}) + "\n", {flag:"wx"});
writeFileSync(join(stage, "inventory.json"), bytes, {flag:"wx"});
writeFileSync(join(stage, "source-receipt.json"), JSON.stringify({
    index:indexName, indexDigest, inventoryDigest:digest(bytes), stagePath:relative(process.cwd(),stage),
    preservedLiveInputs:Object.fromEntries(accepted),
}, null, 2) + "\n", {flag:"wx"});
console.log(JSON.stringify({stage:stageName, paths:inventory.length, objects:written.size, inventory:digest(bytes), preserved:accepted.size}));
