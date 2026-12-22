/** 🛡️ Reads the user installation receipt before executing a repository launcher. */
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { accessSync, closeSync, constants, fstatSync, lstatSync, openSync, readFileSync, readSync, realpathSync, readlinkSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, posix, resolve, win32 } from "node:path";
import { fileURLToPath } from "node:url";

import generationSchema from "../🧬️schema/🧬️generation.json" with { type: "json" };
import installationSchema from "../🧬️schema/🔣️.json" with { type: "json" };
import launcherSchema from "../../../../🚀️launcher/📥️install/🧬️schema/🔣️.json" with { type: "json" };
import layout from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧬️schema/📍️install-layout.json" with { type: "json" };
import release from "../../🔨️build/📦️release/🔣️.json" with { type: "json" };

const definitions = generationSchema.$defs;
const generation = definitions.Protocol.const;
const install = installationSchema.$defs.Protocol.const;
const launcher = launcherSchema.const;
const releasePolicy = release.definitions.publication.const;
const digest = value => typeof value === "string" && /^[a-f0-9]{64}$/.test(value);
const facts = file => lstatSync(file, { throwIfNoEntry: false });
const refused = reason => new Error("Verified native repo installation required: " + reason);

const name = (platform, stem) => stem + (platform === "win32" ? layout.windowsExecutableSuffix : "");

/** 🛤️ Resolves the managed native user layout from the installation policy. */
export function nativeRepoLayoutV1(platform, home, localAppData) {
    if (!["darwin", "linux", "win32"].includes(platform) || !home || /[\r\n\0]/.test(home + localAppData)) throw refused("unsupported host or user root");
    const path = platform === "win32" ? win32 : posix;
    if ((platform === "win32" ? (home + localAppData).includes(";") : home.includes(":")) || !path.isAbsolute(home)
        || (platform === "win32" && !path.isAbsolute(localAppData))) throw refused("absolute user installation roots");
    const root = platform === "win32" ? path.join(localAppData, ...layout.windowsDirectory) : path.join(home, ...layout.unixReceiptDirectory);
    const directory = platform === "win32" ? path.join(root, layout.windowsPublicDirectory) : path.join(home, ...layout.unixDirectory);
    const executable = path.join(directory, name(platform, layout.binaryName));
    if ([root, directory, executable, path.join(directory, ".repo-stage-" + "0".repeat(16)),
        path.join(root, generation.directory, "0".repeat(64), "repo.exe")].some(value => value.length > install.maximumPathLength)) {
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

/** 🌱️ Whether the physical file is a launcher seed, recognized by the identity marker its version line carries (`launcherSeed` in the installation schema), wherever it was installed. */
export function launcherSeedV1(file, platform) {
    try {
        const bytes = physicalBytes(file, install.launcherSeed.maximumBytes);
        return nativeHeader(bytes, platform) && bytes.includes(install.launcherSeed.marker);
    } catch { return false; }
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
    const value = JSON.parse(text);
    const closed = (object, required, optional = []) => object && typeof object === "object" && !Array.isArray(object)
        && required.every(key => Object.hasOwn(object, key))
        && Object.keys(object).every(key => required.includes(key) || optional.includes(key));
    const binary = value?.binary, dispatcher = value?.dispatcher;
    const artifact = (object, role, stem) => closed(object, release.properties[role].required)
        && object.name === name(platform, stem) && digest(object.sha256) && Number.isSafeInteger(object.bytes) && object.bytes > 0;
    const hashes = release.required.filter(key => release.properties[key].$ref === "#/definitions/digest");
    const adopted = value?.adopted;
    if (!closed(value, release.required, ["grantFormat", "dispatcher", "adopted"])
        || (Object.hasOwn(value, "adopted") && !(closed(adopted, release.properties.adopted.required) && release.properties.adopted.required.every(key => digest(adopted[key]))))
        || (Object.hasOwn(value, "grantFormat") && !(Number.isSafeInteger(value.grantFormat) && value.grantFormat >= release.properties.grantFormat.minimum))
        || value.version !== release.properties.version.const || text !== JSON.stringify(value) + "\n"
        || !hashes.every(key => digest(value[key])) || !artifact(binary, "binary", layout.binaryName)
        || binary.sha256 !== binaryDigest || binary.bytes !== bytes
        || (Object.hasOwn(value, "dispatcher") && (!artifact(dispatcher, "dispatcher", releasePolicy.dispatcherStem) || dispatcher.sha256 === binaryDigest))) {
        throw refused("release source receipt binding");
    }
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
    const key = withRelease ? [generation.releaseDomain, platform, receipt.frontend, receipt.release] : [generation.domain, platform, receipt.frontend];
    if (Object.keys(receipt).length !== required.length || !required.every(field => Object.hasOwn(receipt, field))
        || receipt.platform !== platform || !digest(receipt.frontend) || withRelease && !digest(receipt.release)
        || createHash("sha256").update(key.join("\0")).digest("hex") !== id) {
        throw refused("generation receipt");
    }
    const releaseFile = join(directory, releasePolicy.filename);
    let dispatcher;
    if (withRelease) {
        const source = physicalBytes(releaseFile, releasePolicy.maximumReceiptBytes);
        if (createHash("sha256").update(source).digest("hex") !== receipt.release) throw refused("retained release source digest");
        const size = facts(join(directory, name(platform, layout.binaryName)))?.size;
        dispatcher = verifyNativeReleaseReceiptV1(new TextDecoder("utf-8", {fatal:true}).decode(source), platform, receipt.frontend, size).dispatcher;
        if (dispatcher) {
            const artifact = nativeRepoExecutableEvidenceV1(join(directory, dispatcher.name), () => {}, platform);
            if (artifact.digest !== dispatcher.sha256 || artifact.bytes !== dispatcher.bytes) throw refused("retained release dispatcher binding");
        }
    } else if (facts(releaseFile)) throw refused("unexpected release source receipt");
    return { directory, ...receipt, dispatcher };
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
        throw refused("foreign public executable");
    }
    const selected = record(current, "Activation");
    const path = platform === "win32" ? win32 : posix;
    if (!definitions.Activation.properties.mode.enum.includes(selected.mode) || typeof selected.source !== "string"
        || !path.isAbsolute(selected.source) || selected.source.length > install.maximumPathLength) throw refused("activation source");
    const active = pair(root, selected.generation, platform);
    if (active.release && selected.mode !== "release") throw refused("release activation mode");
    const frontend = join(active.directory, name(platform, layout.binaryName));
    verifiedBinary(frontend, active.frontend, platform);
    if (!publicFile) return undefined;
    accessSync(executable, constants.X_OK);
    const actual = nativeRepoDigestV1(executable, () => {}, platform);
    for (const dispatcher of dispatchers) {
        const marker = record(dispatcher, "Dispatch");
        if (marker.digest !== actual) continue;
        const first = marker.generation === selected.generation ? active : pair(root, marker.generation, platform);
        if ((first.dispatcher?.sha256 ?? first.frontend) === actual) {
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

/** 🤝️ Whether the installed command refuses the registry handoff of this checkout (the launcher it carries was built for another runtime pin or registry entries): the same bound handoff the native frontend sends before every pinned entry, so a command that passes its digest receipt but refuses every verb is rebuilt instead of reused. */
export function registryHandoffRefusedV1(executable, root, environment = process.env, probe = "--help") {
    const registry = join(root, launcher.registry);
    const proof = createHash("sha256").update(physicalBytes(registry, 1 << 20)).digest("hex");
    const flag = "--semio-repo-registry-handoff=" + JSON.stringify({ root, sha256: proof });
    try {
        execFileSync(executable, [flag, probe], { cwd: root, env: { ...environment, SEMIO_WORKSPACE_ROOT: root }, stdio: ["ignore", "ignore", "pipe"], timeout: 120000, windowsHide: true });
        return false;
    } catch (error) {
        return /registry handoff refused|Übergabe der Repo-Laufzeitregistratur verweigert/.test(String(error?.stderr ?? ""));
    }
}

/** 🚀️ Whether the published launcher at `published` (the retained seed every native `repo` hands the build verbs to, replaced only by `launcher` setup, never by the installed generation) refuses the registry handoff of this checkout: a launcher built for another runtime pin or entries is refreshed instead of left to refuse every later verb. */
export function launcherHandoffRefusedV1(published, root, environment = process.env) {
    return facts(published)?.isFile() === true && registryHandoffRefusedV1(published, root, environment, "--semio-seed-verify");
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
    try {
        const [first, ...rest] = process.argv.slice(2), root = realpathSync(resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../.."));
        if (first === "--launcher") {
            if (rest.length !== 1) throw refused("exact setup arguments");
            const stale = launcherHandoffRefusedV1(rest[0], root);
            if (stale) console.error("The published launcher refuses the registry handoff of this checkout; it is rebuilt from the checkout.");
            process.stdout.write((stale ? "stale" : "current") + "\n");
        } else {
            if (rest.length) throw refused("exact setup arguments");
            const warm = verifiedNativeRepoV1({bootstrap: first});
            const stale = warm !== "" && registryHandoffRefusedV1(warm, root);
            if (stale) console.error("The installed native repository command refuses the registry handoff of this checkout; it is rebuilt from the checkout.");
            process.stdout.write((stale ? "" : warm) + "\n");
        }
    } catch (error) {
        console.error(error instanceof Error ? error.message : String(error));
        process.exitCode = 1;
    }
}
