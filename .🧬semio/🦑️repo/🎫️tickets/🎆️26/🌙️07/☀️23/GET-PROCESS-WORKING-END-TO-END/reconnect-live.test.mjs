/** 📡️ Checks the dev preview folder-watch wire and replay with an independent WebSocket client. */
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const origin = new URL(process.env.PROCESS_URL ?? "http://127.0.0.1:6022/");
const endpoint = new URL("/semio-stream-mux", origin);
endpoint.protocol = origin.protocol === "https:" ? "wss:" : "ws:";
const folder = mkdtempSync(join(import.meta.dirname, "🗑️generated", "watch-wire-"));
const store = join(folder, ".semio");
mkdirSync(store);

function connect() {
    const socket = new WebSocket(endpoint, "semio.stream-mux.v1");
    const frames = [];
    socket.addEventListener("message", event => frames.push(JSON.parse(event.data)));
    async function frame(kind) {
        const deadline = Date.now() + 10_000;
        while (Date.now() < deadline) {
            const refusal = frames.find(value => value.kind === "end");
            assert.equal(refusal, undefined, JSON.stringify(refusal));
            const result = frames.find(value => value.kind === kind);
            if (result) return result;
            assert.notEqual(socket.readyState, WebSocket.CLOSED, `Socket closed awaiting ${kind}`);
            await Bun.sleep(25);
        }
        throw new Error(`Missing ${kind}: ${JSON.stringify(frames)}`);
    }
    function open(resume) {
        socket.send(JSON.stringify({ kind: "open", stream: 1, route: "backbone.folder", key: `folder://${folder}`, resume, credit: 4 }));
    }
    return { socket, frame, open };
}

const first = connect();
let second;
try {
    const hello = await first.frame("hello");
    assert.equal(first.socket.protocol, "semio.stream-mux.v1");
    first.open(null);
    const opened = await first.frame("opened");
    assert.equal(opened.mode, "fresh");
    assert.equal(opened.epoch, hello.epoch);
    writeFileSync(join(store, "connected"), "first change");
    const seen = await first.frame("data");
    assert.equal(seen.data, "changed");
    assert.ok(seen.seq > opened.seq);
    first.socket.close(1000, "test reconnect");
    const closeDeadline = Date.now() + 5_000;
    while (first.socket.readyState !== WebSocket.CLOSED && Date.now() < closeDeadline) await Bun.sleep(25);
    assert.equal(first.socket.readyState, WebSocket.CLOSED);
    writeFileSync(join(store, "disconnected"), "second change");
    await Bun.sleep(700);
    second = connect();
    assert.equal((await second.frame("hello")).epoch, hello.epoch);
    second.open({ epoch: hello.epoch, seq: seen.seq });
    const resumed = await second.frame("opened");
    assert.equal(resumed.mode, "resumed");
    assert.equal(resumed.seq, seen.seq);
    const replay = await second.frame("data");
    assert.equal(replay.data, "changed");
    assert.ok(replay.seq > seen.seq);
    console.log(JSON.stringify({ fresh: opened.seq, beforeDisconnect: seen.seq, resumed: resumed.seq, replayed: replay.seq }));
} finally {
    second?.socket.close();
    first.socket.close();
}
