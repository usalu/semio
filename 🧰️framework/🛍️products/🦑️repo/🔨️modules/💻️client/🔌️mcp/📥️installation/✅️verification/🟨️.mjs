/** 🛡️ Reads the user installation receipt before executing a repository launcher. */
import { createHash } from "node:crypto";
import { accessSync, closeSync, constants, fstatSync, lstatSync, openSync, readFileSync, readSync, realpathSync, readlinkSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, posix, resolve, win32 } from "node:path";
import { fileURLToPath } from "node:url";

const load = name => JSON.parse(readFileSync(new URL("../🧬️schema/" + name, import.meta.url), "utf8"));
const definitions = load("🧬️generation.json").$defs;
const generation = definitions.Protocol.const;
const install = load("🔣️.json").$defs.Protocol.const;
const release = JSON.parse(readFileSync(new URL("../../🔨️build/📦️release/🔣️.json", import.meta.url), "utf8"));
const releasePolicy = release.definitions.publication.const;
const digest = value => typeof value === "string" && /^[a-f0-9]{64}$/.test(value);
const facts = file => lstatSync(file, { throwIfNoEntry: false });
const refused = reason => new Error("Verified native repo installation required: " + reason);

const name = (platform, stem) => stem + (platform === "win32" ? ".exe" : "");

/** 🛤️ Resolves the managed native user layout from the installation policy. */
export function nativeRepoLayoutV1(platform, home, localAppData) {
    if (!["darwin", "linux", "win32"].includes(platform) || !home || /[\r\n\0]/.test(home + localAppData)) throw refused("unsupported host or user root");
    const path = platform === "win32" ? win32 : posix;
    if ((platform === "win32" ? (home + localAppData).includes(";") : home.includes(":")) || !path.isAbsolute(home)
        || (platform === "win32" && !path.isAbsolute(localAppData))) throw refused("absolute user installation roots");
    const root = platform === "win32" ? path.join(localAppData, ...install.windowsDirectory) : path.join(home, ...install.unixReceiptDirectory);
    const directory = platform === "win32" ? path.join(root, install.windowsPublicDirectory) : path.join(home, ...install.unixDirectory);
    const executable = path.join(directory, name(platform, "repo"));
    if ([root, directory, executable, path.join(directory, ".repo-stage-" + "0".repeat(16)),
        path.join(root, generation.directory, "0".repeat(64), install.backendName + ".exe")].some(value => value.length > install.maximumPathLength)) {
        throw refused("host path contract");
    }
    return { root, directory, executable };
}

function physicalDirectory(path) {
    if (!facts(path)?.isDirectory()) throw refused("physical directory " + path);
}

function sameFile(file, before, after) {
    const present = facts(file);
    return present?.isFile() && present.ino === before.ino && present.dev === before.dev
        && before.ino === after.ino && before.dev === after.dev && before.size === after.size
        && before.mtimeMs === after.mtimeMs && before.ctimeMs === after.ctimeMs;
}

function readPhysical(file, minimum, maximum, read) {
    const original = facts(file);
    if (!original?.isFile()) throw refused("physical file " + file);
    const fd = openSync(file, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
    try {
        const before = fstatSync(fd);
        if (!before.isFile() || !sameFile(file, original, before) || before.size < minimum || before.size > maximum) {
            throw refused("bounded original file " + file);
        }
        const value = read(fd, before.size);
        if (!sameFile(file, before, fstatSync(fd))) throw refused("file changed while reading " + file);
        return value;
    } finally { closeSync(fd); }
}

/** 🔏️ Hashes an owned binary through a bounded descriptor, checking it did not change. */
export function nativeRepoExecutableEvidenceV1(file, check, platform) {
    return readPhysical(file, 4, install.maximumBinaryBytes, (fd, size) => {
        const buffer = Buffer.alloc(Math.min(size, 1 << 20));
        const hash = createHash("sha256");
        let offset = 0;
        while (offset < size) {
            check();
            const count = readSync(fd, buffer, 0, Math.min(buffer.length, size - offset), offset);
            if (!count) throw refused("executable shortened " + file);
            if (offset === 0 && platform !== undefined && !nativeHeader(buffer.subarray(0, count), platform)) throw refused("platform executable " + file);
            hash.update(buffer.subarray(0, count));
            offset += count;
        }
        return { digest: hash.digest("hex"), bytes: size };
    });
}

/** 🔏️ Returns the digest of the same physically observed executable. */
export function nativeRepoDigestV1(file, check, platform) {
    return nativeRepoExecutableEvidenceV1(file, check, platform).digest;
}

function nativeHeader(header, platform) {
    if (platform === "linux") return header.subarray(0, 4).equals(Buffer.from([0x7f, 0x45, 0x4c, 0x46]));
    if (platform === "win32") return header[0] === 0x4d && header[1] === 0x5a;
    return ["cffaedfe", "cefaedfe", "feedfacf", "feedface", "cafebabe", "bebafeca", "cafebabf", "bfbafeca"]
        .includes(header.subarray(0, 4).toString("hex"));
}

function physicalBytes(file, maximum) {
    return readPhysical(file, 2, maximum, (fd, size) => {
        const bytes = Buffer.alloc(size);
        let offset = 0;
        while (offset < size) {
            const count = readSync(fd, bytes, offset, size - offset, offset);
            if (!count) throw refused("short record " + file);
            offset += count;
        }
        return bytes;
    });
}

function record(file, definition) {
    const value = JSON.parse(physicalBytes(file, generation.maximumRecordBytes).toString("utf8"));
    const required = definitions[definition]?.required;
    if (!value || Array.isArray(value) || typeof value !== "object" || value.version !== generation.version
        || required && (Object.keys(value).length !== required.length || !required.every(key => Object.hasOwn(value, key)))) {
        throw refused("closed " + definition + " record");
    }
    return value;
}

/** 🧾️ Binds closed retained release provenance to the exact compiler executable bytes. */
export function verifyNativeReleaseReceiptV1(text, platform, binaryDigest, bytes) {
    const value = JSON.parse(text), binary = value?.binary;
    const closed = (object, required) => object && typeof object === "object" && !Array.isArray(object)
        && Object.keys(object).length === required.length && required.every(key => Object.hasOwn(object, key));
    const hashes = release.required.filter(key => release.properties[key].$ref === "#/definitions/digest");
    if (!closed(value, release.required) || value.version !== release.properties.version.const || text !== JSON.stringify(value) + "\n"
        || !hashes.every(key => digest(value[key])) || !closed(binary, release.properties.binary.required)
        || binary.name !== name(platform, "repo") || binary.sha256 !== binaryDigest || !digest(binary.sha256)
        || !Number.isSafeInteger(binary.bytes) || binary.bytes < 1 || binary.bytes !== bytes) throw refused("release source receipt binding");
    return value;
}

function pair(root, id, platform) {
    if (!digest(id)) throw refused("generation identifier");
    const generations = join(root, generation.directory);
    physicalDirectory(generations);
    const directory = join(generations, id);
    physicalDirectory(directory);
    const receipt = record(join(directory, generation.receipt));
    const withRelease = Object.hasOwn(receipt, "release");
    const required = definitions[withRelease ? "ReleasePair" : "Pair"].required;
    const key = withRelease ? [generation.releaseDomain, platform, receipt.frontend, receipt.release] : [generation.domain, platform, receipt.frontend, receipt.backend ?? ""];
    if (Object.keys(receipt).length !== required.length || !required.every(field => Object.hasOwn(receipt, field))
        || receipt.platform !== platform || !digest(receipt.frontend) || receipt.backend !== null && !digest(receipt.backend)
        || withRelease && (!digest(receipt.release) || receipt.backend !== null)
        || createHash("sha256").update(key.join("\0")).digest("hex") !== id) {
        throw refused("generation receipt");
    }
    const releaseFile = join(directory, releasePolicy.filename);
    if (withRelease) {
        const source = physicalBytes(releaseFile, releasePolicy.maximumReceiptBytes);
        if (createHash("sha256").update(source).digest("hex") !== receipt.release) throw refused("retained release source digest");
        const size = facts(join(directory, name(platform, "repo")))?.size;
        verifyNativeReleaseReceiptV1(new TextDecoder("utf-8", {fatal:true}).decode(source), platform, receipt.frontend, size);
    } else if (facts(releaseFile)) throw refused("unexpected release source receipt");
    return { directory, ...receipt };
}

function verifiedBinary(file, expected, platform) {
    accessSync(file, constants.X_OK);
    if (!digest(expected) || nativeRepoDigestV1(file, () => {}, platform) !== expected) throw refused("digest of " + file);
}

function samePath(left, right, platform) {
    const canonical = path => platform === "win32" ? path.toLowerCase() : path;
    return canonical(left) === canonical(right);
}

function verifiedNativeSelection({platform = process.platform, home = homedir(), localAppData = process.env.LOCALAPPDATA ?? "", bootstrap} = {}) {
    const {root, directory, executable} = nativeRepoLayoutV1(platform, home, localAppData);
    if (facts(root)) physicalDirectory(root);
    if (facts(directory)) physicalDirectory(directory);
    const current = join(root, generation.pointer);
    const dispatchers = [generation.nativeDispatch, generation.pendingDispatch, generation.dispatch].map(name => join(root, name)).filter(facts);
    const publicFile = facts(executable);
    if (!facts(current) && !dispatchers.length) {
        if (!publicFile) return undefined;
        if (publicFile.isSymbolicLink() && platform !== "win32" && bootstrap) {
            const target = resolve(dirname(executable), readlinkSync(executable));
            if (samePath(target, resolve(bootstrap), platform) || (facts(bootstrap)?.isFile() && realpathSync(executable) === realpathSync(bootstrap))) return undefined;
        }
        const legacy = join(root, install.receiptFile);
        if (publicFile.isFile() && facts(legacy)) {
            const receipt = record(legacy, "previous");
            if (receipt.platform === platform && typeof receipt.executable === "string" && samePath(receipt.executable, executable, platform)) {
                verifiedBinary(executable, receipt.digest, platform);
                return undefined;
            }
        }
        throw refused("foreign public executable");
    }
    const selected = record(current, "Activation");
    const path = platform === "win32" ? win32 : posix;
    if (!definitions.Activation.properties.mode.enum.includes(selected.mode) || typeof selected.source !== "string"
        || !path.isAbsolute(selected.source) || selected.source.length > install.maximumPathLength) throw refused("activation source");
    const active = pair(root, selected.generation, platform);
    if (active.release && selected.mode !== "release") throw refused("release activation mode");
    const frontend = join(active.directory, name(platform, "repo"));
    verifiedBinary(frontend, active.frontend, platform);
    const backend = join(active.directory, name(platform, install.backendName));
    if (active.backend !== null) verifiedBinary(backend, active.backend, platform);
    else if (facts(backend)) throw refused("unexpected backend in the native generation");
    if (!publicFile) return undefined;
    accessSync(executable, constants.X_OK);
    const actual = nativeRepoDigestV1(executable, () => {}, platform);
    for (const dispatcher of dispatchers) {
        const marker = record(dispatcher, "Dispatch");
        if (marker.digest !== actual) continue;
        const first = marker.generation === selected.generation ? active : pair(root, marker.generation, platform);
        if (first.frontend === actual && (dispatcher.endsWith(generation.dispatch) || first.backend === null)) {
            if (selected.mode === "release" && !active.release) return undefined;
            return {dispatcher:executable,frontend,digest:active.frontend,releaseDigest:active.release};
        }
    }
    throw refused("dispatcher receipt");
}

/** 🔎️ Returns the warm dispatcher path, an empty string for cold setup, or refuses foreign/damaged custody. */
export function verifiedNativeRepoV1(options) {
    return verifiedNativeSelection(options)?.dispatcher ?? "";
}

/** 🔏️ Returns the physical frontend of the verified active release independently of the stable dispatcher. */
export function verifiedInstalledNativeReleaseV1(options) {
    const selected = verifiedNativeSelection(options);
    if (!selected?.releaseDigest) return undefined;
    return Object.freeze({executable:selected.frontend,digest:selected.digest,releaseDigest:selected.releaseDigest});
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
    try {
        const [bootstrap, ...extra] = process.argv.slice(2);
        if (extra.length) throw refused("exact setup arguments");
        process.stdout.write(verifiedNativeRepoV1({bootstrap}) + "\n");
    } catch (error) {
        console.error(error instanceof Error ? error.message : String(error));
        process.exitCode = 1;
    }
}
