import {expect, test} from "bun:test";
import {closeSync, existsSync, fstatSync, linkSync, mkdirSync, mkdtempSync, openSync, readFileSync, rmSync, statSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {takeHostLockV1, releaseHostLockV1} from "../🟦️.ts";
import schema from "../🧬️schema/ledger.json" with {type:"json"};
import fixture from "./shared-writer.json" with {type:"json"};
import policy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import type {HostCapacityPolicyV1} from "../../📏️decision/🟦️.ts";

test("shares the capacity transaction owner directory across writers", () => {
    const directory = mkdtempSync(join(tmpdir(), "capacity-writer-"));
    const lock = join(directory, fixture.lock);
    const owner = join(lock, fixture.ownerFile);
    const now = Date.now();
    const liveOwner = fixture.owner.replace("123:100000", process.pid + ":" + now);
    const wait = policy.hostCapacity as HostCapacityPolicyV1;
    try {
        expect(schema.const.writerDirectory).toBe(fixture.lock);
        expect(schema.const.writerOwnerFile).toBe(fixture.ownerFile);
        mkdirSync(lock);
        writeFileSync(owner, liveOwner);
        expect(takeHostLockV1(directory, now, wait, process.pid)).toBe(fixture.contended);
        expect(readFileSync(owner, "utf8")).toBe(liveOwner);
        rmSync(lock, {recursive:true});
        expect(takeHostLockV1(directory, now, wait, process.pid)).toBe(fixture.unlocked);
        expect(existsSync(owner)).toBe(true);
        releaseHostLockV1(directory, process.pid);
        expect(existsSync(lock)).toBe(false);
    } finally { rmSync(directory, {recursive:true, force:true}); }
});

const worker = process.env.SEMIO_TEST_CAPACITY_WRITER;
test.skipIf(!worker)("the live Rust and TypeScript writers exclude each other", async () => {
    const directory = mkdtempSync(join(tmpdir(), "capacity-writer-pair-"));
    const wait = policy.hostCapacity as HostCapacityPolicyV1;
    const run = [worker!, "--exact", "tests::shared_writer_peer_entry", "--nocapture"];
    const env = {...process.env, SEMIO_TEST_GATE_PATH: directory};
    mkdirSync(join(directory, schema.const.grantsDirectory));
    mkdirSync(join(directory, schema.const.queueDirectory));
    try {
        expect(takeHostLockV1(directory, Date.now(), wait, process.pid)).toBe(true);
        const detached = Bun.spawnSync(run, {env});
        expect(detached.exitCode).toBe(0);
        expect(detached.stdout.toString()).toContain("writer=busy");
        releaseHostLockV1(directory, process.pid);
        const peer = Bun.spawn(run, {stdin:"pipe", stdout:"pipe", env:{...env, SEMIO_TEST_GATE_HOLD:"1"}});
        const reader = peer.stdout.getReader();
        try {
            const decoder = new TextDecoder();
            let received = "";
            while (!received.includes("writer=held")) {
                const part = await reader.read();
                if (part.done) throw Error(received);
                received += decoder.decode(part.value, {stream:true});
            }
            expect(takeHostLockV1(directory, Date.now(), wait, process.pid)).toBe(false);
        } finally {
            peer.stdin.write("q");
            peer.stdin.end();
            reader.releaseLock();
            expect(await peer.exited).toBe(0);
        }
        expect(takeHostLockV1(directory, Date.now(), wait, process.pid)).toBe(true);
    } finally {
        releaseHostLockV1(directory, process.pid);
        rmSync(directory, {recursive:true, force:true});
    }
});

test("distinguishes a replaced owner file from a hard-linked one by device, inode and link count", () => {
    const directory = mkdtempSync(join(tmpdir(), "capacity-replaced-"));
    const owner = join(directory, fixture.ownerFile);
    const cases = fixture.replacedWhileWaiting;
    try {
        writeFileSync(owner, cases.predecessor);
        const held = openSync(owner, "r+");
        const before = fstatSync(held);
        rmSync(owner);
        writeFileSync(owner, cases.successor);
        const named = statSync(owner);
        expect(named.ino !== before.ino || named.dev !== before.dev).toBe(cases.successorContends);
        expect(fstatSync(held).nlink).toBe(0);
        rmSync(owner);
        writeFileSync(owner, cases.predecessor);
        const linked = openSync(owner, "r+");
        linkSync(owner, join(directory, cases.hardLinkName));
        expect(fstatSync(linked).nlink > 1).toBe(cases.hardLinkRefused);
        closeSync(held);
        closeSync(linked);
    } finally { rmSync(directory, {recursive:true, force:true}); }
});
