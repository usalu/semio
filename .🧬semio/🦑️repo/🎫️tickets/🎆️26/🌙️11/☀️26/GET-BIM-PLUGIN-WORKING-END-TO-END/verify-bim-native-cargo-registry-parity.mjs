
import {createHash} from "node:crypto";
import {createReadStream, lstatSync, readFileSync} from "node:fs";
import {homedir} from "node:os";
import {join, resolve} from "node:path";

export const registryPath = "🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json";
const sha = (data) => createHash("sha256").update(data).digest("hex");
const fleet = join(homedir(),"Library","Application Support","semio","fleet","entry","native");
const local = join(homedir(),".local","share","semio","repo","g","b9152182953bd95aa53363642f8f3b822b30956223aa38fdbcfd88944dcd0c51");

async function inspectBinary(binary, expected) {
    const registry = readFileSync(registryPath);
    if (registry.length === 0 || registry.length > 1 << 20) throw Error("Registry probe requires a bounded nonempty input");
    const stat = lstatSync(binary);
    if (!stat.isFile()) throw Error("Native entry must be a physical file");
    const hash = createHash("sha256");
    let carry = Buffer.alloc(0);
    let matched = false;
    for await (const part of createReadStream(binary, {highWaterMark:1 << 20})) {
        hash.update(part);
        if (matched) continue;
        const window = Buffer.concat([carry,part]);
        matched = window.includes(registry);
        carry = matched ? Buffer.alloc(0) : window.subarray(Math.max(0,window.length-(registry.length-1)));
    }
    const after = lstatSync(binary);
    if (stat.dev !== after.dev || stat.ino !== after.ino || stat.size !== after.size || stat.mtimeMs !== after.mtimeMs) {
        throw Error("Native entry changed during registry verification");
    }
    const actual = hash.digest("hex");
    return {path: binary, gatePath: join(fleet,"gate.json"), registryPath: resolve(registryPath), registry: sha(registry),
        registryBytes: registry.length, registryModified: lstatSync(registryPath).mtime.toISOString(), binary: actual, digestVerified: expected === actual,
        exactRegistryEmbedded: matched, dev: stat.dev, ino: stat.ino, size: stat.size, mtimeMs: stat.mtimeMs};
}

export async function verifiedFleetCargoEntry() {
    if (process.platform !== "darwin") throw Error("This fleet native entry path is for macOS");
    const gate = JSON.parse(readFileSync(join(fleet,"gate.json"),"utf8"));
    if (gate.version !== 1 || gate.ok !== true || !/^[a-f0-9]{64}$/.test(gate.sha256)) {
        throw Error("Fleet native entry lacks a successful integrity gate");
    }
    const result = await inspectBinary(join(fleet,"repo"),gate.sha256);
    if (!result.digestVerified || !result.exactRegistryEmbedded) throw Error("Fleet native entry does not match the live Cargo registry");
    return result;
}

if (import.meta.main) {
    const fleetEntry=await verifiedFleetCargoEntry();
    const localEntry=await inspectBinary(join(local,"repo"),JSON.parse(readFileSync(join(local,"release-source.json"),"utf8")).binary.sha256);
    for(const [name,entry] of [["active-fleet-entry",fleetEntry],["installed-generation-b915",localEntry]]) {
        const {registry,registryBytes,registryModified,binary,digestVerified,exactRegistryEmbedded}=entry;
        console.log(JSON.stringify({name,registry,registryBytes,registryModified,binary,digestVerified,exactRegistryEmbedded}));
    }
}
