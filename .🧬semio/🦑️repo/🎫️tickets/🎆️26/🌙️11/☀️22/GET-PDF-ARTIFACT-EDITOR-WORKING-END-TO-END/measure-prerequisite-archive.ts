import {createHash} from "node:crypto";
import {createReadStream} from "node:fs";
import {lstat} from "node:fs/promises";
import {join} from "node:path";
import {Transform, Writable} from "node:stream";
import {pipeline} from "node:stream/promises";
import {createGzip} from "node:zlib";

const root = join(import.meta.dir, "🗑️generated", "prerequisites-custody-LU4pBk");
const receipt = await Bun.file(join(root, "receipt.json")).json();
if (receipt.version !== 1 || receipt.state !== "complete" || receipt.cargoFinished !== "prototype" ||
    receipt.files.length !== 2) throw Error("Expected the completed Stdio and Space compiler receipt.");
for (const name of ["semio_hub_stdio_component.wasm", "semio_hub_space_component.wasm"]) {
    const row = receipt.files.find(item => item.name === name);
    const path = join(root, name);
    const before = await lstat(path, {bigint: true});
    if (!before.isFile() || before.nlink !== 1n || !row || before.size !== BigInt(row.stamp.size)) throw Error("Invalid custody " + name);
    const hash = createHash("sha256");
    let estimated = 0;
    await pipeline(createReadStream(path), new Transform({
        transform(chunk, _encoding, done) { hash.update(chunk); done(null, chunk); },
    }), createGzip({level: 4}), new Writable({
        write(chunk, _encoding, done) { estimated += chunk.length; done(); },
    }));
    const actual = hash.digest("hex");
    const after = await lstat(path, {bigint: true});
    if (actual !== row.sha256 || before.ino !== after.ino || before.mtimeNs !== after.mtimeNs || before.ctimeNs !== after.ctimeNs) {
        throw Error("Custody changed " + name);
    }
    const holders = Bun.spawnSync(["lsof", "-nP", path]);
    if (holders.exitCode !== 1 || holders.stdout.length || holders.stderr.length) throw Error("Component has an open holder " + name);
    console.log(JSON.stringify({name, size: Number(before.size), allocated: Number(before.blocks)*512, estimated, sha256: actual}));
}
