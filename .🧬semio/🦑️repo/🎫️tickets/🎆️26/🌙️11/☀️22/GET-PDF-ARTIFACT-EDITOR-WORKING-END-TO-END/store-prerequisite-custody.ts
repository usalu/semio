import {createHash} from "node:crypto";
import {createReadStream, createWriteStream} from "node:fs";
import {link, lstat, mkdtemp, rm, unlink} from "node:fs/promises";
import {join} from "node:path";
import {Transform, Writable} from "node:stream";
import {pipeline} from "node:stream/promises";
import {createGunzip, createGzip} from "node:zlib";

const [mode] = process.argv.slice(2);
if (mode !== "archive" && mode !== "restore" && mode !== "verify") throw Error("Choose archive, restore, or verify.");
const directory = join(import.meta.dir, "🗑️generated", "prerequisites-custody-LU4pBk");
const root = await lstat(directory, {bigint: true});
if (!root.isDirectory() || root.isSymbolicLink()) throw Error("Expected the physical custody directory.");
const receipt = await Bun.file(join(directory, "receipt.json")).json();
const names = ["semio_hub_stdio_component.wasm", "semio_hub_space_component.wasm"];
if (receipt.version !== 1 || receipt.state !== "complete" || receipt.cargoFinished !== "prototype" ||
    receipt.files.length !== names.length || names.some(name => receipt.files.filter(row => row.name === name).length !== 1)) {
    throw Error("Expected the complete two-component compiler receipt.");
}

const checkRegular = async (path: string) => {
    const file = await lstat(path, {bigint:true});
    if (!file.isFile() || file.isSymbolicLink() || file.dev !== root.dev || file.nlink !== 1n) {
        throw Error("Expected a single-link regular custody file " + path);
    }
    return file;
};
const requireNoHolder = (path: string) => {
    const probe = Bun.spawnSync(["lsof", "-nP", path]);
    if (probe.exitCode !== 1 || probe.stdout.length || probe.stderr.length) throw Error("Custody holder or lsof error for " + path);
};
const witness = (row: {sha256:string; stamp:{size:string}}) => {
    const hash = createHash("sha256");
    const expected = Number(row.stamp.size);
    if (!Number.isSafeInteger(expected) || expected <= 0 || !/^[0-9a-f]{64}$/.test(row.sha256)) {
        throw Error("Invalid component receipt.");
    }
    let bytes = 0;
    return {
        stream: new Transform({
            transform(chunk, _encoding, done) {
                bytes += chunk.length;
                if (bytes > expected) { done(Error("Component exceeds its receipt.")); return; }
                hash.update(chunk);
                done(null, chunk);
            },
        }),
        verify() {
            if (bytes !== expected || hash.digest("hex") !== row.sha256) throw Error("Component digest or size differs from its receipt.");
        },
    };
};
const discard = () => new Writable({write(_chunk, _encoding, done) { done(); }});
const verify = async (path: string, row, compressed: boolean) => {
    const observed = witness(row);
    const input = createReadStream(path);
    if (compressed) await pipeline(input, createGunzip(), observed.stream, discard());
    else await pipeline(input, observed.stream, discard());
    observed.verify();
};

const scratch = mode === "verify" ? undefined : await mkdtemp(join(directory, "archive-"));
try {
    for (const name of names) {
        const row = receipt.files.find(item => item.name === name);
        const component = join(directory, name);
        const archive = component + ".gz";
        if (mode === "verify") {
            await checkRegular(archive);
            await verify(archive, row, true);
            console.log(JSON.stringify({name, sha256: row.sha256, verified: true}));
            continue;
        }
        const candidate = join(scratch!, name);
        if (mode === "restore") {
            await checkRegular(archive);
            if (await Bun.file(component).exists()) {
                await checkRegular(component);
                await verify(component, row, false);
            } else {
                const restored = witness(row);
                await pipeline(createReadStream(archive), createGunzip(), restored.stream, createWriteStream(candidate, {flags:"wx",mode:0o600}));
                restored.verify();
                await link(candidate, component);
                await unlink(candidate);
                await checkRegular(component);
                await verify(component, row, false);
            }
            console.log(JSON.stringify({name, sha256: row.sha256, restored: true}));
            continue;
        }
        if (!(await Bun.file(component).exists())) {
            await checkRegular(archive);
            await verify(archive, row, true);
            console.log(JSON.stringify({name, sha256: row.sha256, alreadyArchived: true}));
            continue;
        }
        const before = await checkRegular(component);
        requireNoHolder(component);
        if (!(await Bun.file(archive).exists())) {
            const original = witness(row);
            await pipeline(createReadStream(component), original.stream, createGzip({level:4}), createWriteStream(candidate, {flags:"wx",mode:0o600}));
            original.verify();
            await verify(candidate, row, true);
            await link(candidate, archive);
            await unlink(candidate);
        }
        const stored = await checkRegular(archive);
        await verify(archive, row, true);
        const externalCheck = Bun.spawnSync(["gzip", "-t", archive]);
        if (externalCheck.exitCode !== 0) throw Error("Independent gzip verification failed " + name);
        const current = await checkRegular(component);
        if (before.ino !== current.ino || before.mtimeNs !== current.mtimeNs || before.ctimeNs !== current.ctimeNs ||
            before.size !== current.size) throw Error("Expanded custody changed " + name);
        requireNoHolder(component);
        await unlink(component);
        console.log(JSON.stringify({name, sha256: row.sha256, bytes: Number(before.size),
            allocatedBefore: Number(before.blocks)*512, allocatedAfter: Number(stored.blocks)*512}));
    }
} finally {
    if (scratch) await rm(scratch, {recursive:true,force:true});
}
