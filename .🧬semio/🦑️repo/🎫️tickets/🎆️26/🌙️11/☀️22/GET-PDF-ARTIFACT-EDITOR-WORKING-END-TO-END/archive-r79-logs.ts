import {createHash} from "node:crypto";
import {createReadStream, createWriteStream} from "node:fs";
import {link, lstat, mkdtemp, rm, unlink} from "node:fs/promises";
import {join} from "node:path";
import {Transform, Writable} from "node:stream";
import {pipeline} from "node:stream/promises";
import {createGunzip, createGzip} from "node:zlib";

const selection = process.argv[2];
if (process.argv.length > 3) throw Error("Unexpected archive selection.");
const history = new Map([
    [undefined, {
        directory: "acc-r79", cutoff: "2026-12-10T00:00:00Z",
        names: ["media-in-reload5.log", "media-in-reload6.log", "native-failures.log",
            "media-in-reload9.log", "media-in-reload10.log", "media-in-reload.log"],
    }],
    ["--legacy-cargo", {
        directory: "a-6cOCKS", cutoff: "2026-12-10T00:00:00Z",
        names: ["cargo-pdf-native.log.err", "cargo-stdio-contract-editing-details.log.err"],
    }],
    ["--connected-history", {
        directory: "", cutoff: "2026-12-10T12:00:00Z",
        names: ["r80-connected-owner-resume-mcp.log", "r80-connected-owner-fresh.log"],
    }],
]).get(selection);
if (!history) throw Error("Unexpected archive selection.");
const root = join(import.meta.dir, "🗑️generated", history.directory);
const {names} = history;
const directory = await lstat(root, {bigint: true});
if (!directory.isDirectory() || directory.isSymbolicLink()) throw Error("Expected an owned log directory.");
const cutoff = BigInt(Date.parse(history.cutoff)) * 1_000_000n;
const held = (path: string) => {
    const probe = Bun.spawnSync(["lsof", "-nP", path]);
    if (probe.exitCode !== 1 || probe.stdout.length || probe.stderr.length) return true;
    return false;
};
const hashArchive = async (archive: string) => {
    const hash = createHash("sha256");
    await pipeline(createReadStream(archive), createGunzip(), new Writable({
        write(chunk, _encoding, done) { hash.update(chunk); done(); },
    }));
    return hash.digest("hex");
};
const scratch = await mkdtemp(join(root, "verified-archive-"));
try {
    for (const name of names) {
        const path = join(root, name);
        const initial = await lstat(path, {bigint: true});
        if (!initial.isFile() || initial.nlink !== 1n || initial.dev !== directory.dev ||
            initial.mtimeNs >= cutoff || held(path)) throw Error("Log is not eligible: " + name);
        const candidate = join(scratch, name + ".gz");
        const archive = path + ".gz";
        const hash = createHash("sha256");
        await pipeline(createReadStream(path), new Transform({
            transform(chunk, _encoding, done) { hash.update(chunk); done(null, chunk); },
        }), createGzip({level: 4}), createWriteStream(candidate, {flags: "wx", mode: 0o600}));
        const digest = hash.digest("hex");
        if (await hashArchive(candidate) !== digest) throw Error("Archive does not reproduce " + name);
        await link(candidate, archive);
        const current = await lstat(path, {bigint: true});
        if (["ino", "dev", "nlink", "size", "mtimeNs", "ctimeNs"].some(field =>
            current[field as keyof typeof current] !== initial[field as keyof typeof initial]) || held(path)) {
            throw Error("Log changed before retirement: " + name);
        }
        const stored = await lstat(archive, {bigint: true});
        await unlink(path);
        console.log(JSON.stringify({name, sha256: digest, bytes: Number(initial.size),
            allocatedBefore: Number(initial.blocks) * 512, allocatedAfter: Number(stored.blocks) * 512}));
    }
} finally {
    await rm(scratch, {recursive: true, force: true});
}
