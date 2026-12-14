import {createHash} from "node:crypto";
import {existsSync, readFileSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
const generated = join(import.meta.dir, "🗑️generated");
const source = join(generated, "host-sampling-and-sweep-deferral");
const target = join(generated, "host-sampling-build-recovery");
const graph = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph";
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
function verified(path: string, digest: string) {
    const value = readFileSync(path);
    if (hash(value) !== digest) throw Error("Changed source " + path);
    return value.toString();
}
function replace(body: string, anchor: string, revised: string) {
    if (body.split(anchor).length !== 2) throw Error("Unexpected anchor " + anchor);
    return body.replace(anchor, () => revised);
}
const rows: [string, string, string, string][] = JSON.parse(verified(join(source, "updates.json"), "1c57e83ed0bdaa75afffd5c96b4462f993d6f0b0ec24365252360319dffa18e1"));
if (existsSync(target)) throw Error("Stage already exists");
const sources = new Map(rows.map(([path, live, pre, post]) => {
    verified(path, live);
    return [path, {live, pre, body: verified(join(source, "tree", path), post)}] as const;
}));

const ownerPool = graph + "/📥️inference/📦️project-nodes/🌐️owner-pool/🏃️runner/🟨️.mjs";
const ownerPin = "364dfd5ec3370f47a072ea9e72dd20bc6e6ba83b9b459729d49ad1d9aa0e8ffe";
let owner = replace(verified(ownerPool, ownerPin), "{ hostAvailableOrFreeBytesV1 }", "{ hostAvailableBytesV1 }");
const sizing = 'export const defaultOwnerPoolCapacityV1 = async ({ children, childMegabytes }) => ownerPoolSizingV1({ host: { cores: availableParallelism(), totalMegabytes: Math.round(totalmem() / MEGABYTE), availableMegabytes: Math.round(hostAvailableOrFreeBytesV1() / MEGABYTE), pressure: "normal", load: null, swapOutMegabytesPerSecond: null, foreground: { cpu: 1, unrealizedMegabytes: 0, waiters: 0 } }, children, childMegabytes });';
owner = replace(owner, sizing, [
    'export const defaultOwnerPoolCapacityV1 = async ({ children, childMegabytes }) => {',
    '  const availableBytes = hostAvailableBytesV1();',
    '  const sizing = ownerPoolSizingV1({ host: { cores: availableParallelism(), totalMegabytes: Math.round(totalmem() / MEGABYTE), availableMegabytes: Math.round((availableBytes ?? 0) / MEGABYTE), pressure: "normal", load: null, swapOutMegabytesPerSecond: null, foreground: { cpu: 1, unrealizedMegabytes: 0, waiters: 0 } }, children, childMegabytes });',
    '  return availableBytes === undefined ? { ...sizing, children: 0, reason: "nothing-fits", limit: { ...sizing.limit, limit: "memory" } } : sizing;',
    '};',
].join("\n"));
sources.set(ownerPool, {live: ownerPin, pre: ownerPin, body: owner});

const farmRoot = graph + "/🧮️derived-nodes/🧩️closure-kinds/🏭️walk-farm";
const farm = farmRoot + "/🟨️.mjs";
const farmPin = "fe923dec4711b11973d94d7fa68d8e81f9ae662ae20a1f6b1bb6ef3e9f6db390";
let farmBody = replace(verified(farm, farmPin), "import{hostAvailableOrFreeBytesV1}", "import{hostAvailableBytesV1}");
farmBody = replace(farmBody, "availableBytes:hostAvailableOrFreeBytesV1()", "availableBytes:hostAvailableBytesV1()??0");
farmBody = replace(farmBody, "return size<2?0:size;", "return size>=2?size:0;");
sources.set(farm, {live: farmPin, pre: farmPin, body: farmBody});

const test = farmRoot + "/🧪️tests/🟦️.ts";
const testPin = "cf568b6a439dc2727035ef5e870be5f1d1a3a14c1eed4c5117a764aa7ac46ec7";
const lastTest = " expect(walkFarmSizeV1({cpus:16,availableBytes:2*gb,reserveBytes:gb})).toBe(0);";
const testBody = replace(verified(test, testPin), lastTest, lastTest + "\n expect(walkFarmSizeV1({cpus:16,availableBytes:undefined})).toBe(0);\n expect(walkFarmSizeV1({cpus:16,availableBytes:NaN})).toBe(0);");
sources.set(test, {live: testPin, pre: testPin, body: testBody});

const staging = mkdtempSync(target + "-"), updates = [];
for (const [path, {live, pre, body}] of sources.entries()) {
    if (body.includes("hostAvailableOrFreeBytesV1")) throw Error("Stale sampler consumer " + path);
    const out = join(staging, "tree", path);
    mkdirSync(dirname(out), {recursive: true});
    writeFileSync(out, body);
    updates.push([path, live, pre, hash(body)]);
}
const normalized = JSON.stringify(updates) + "\n";
writeFileSync(join(staging, "updates.json"), normalized);
renameSync(staging, target);
console.log(JSON.stringify({manifest: hash(normalized), paths: updates.length}));
