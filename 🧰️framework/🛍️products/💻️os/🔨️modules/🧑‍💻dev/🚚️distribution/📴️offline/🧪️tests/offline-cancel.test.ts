import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { setImmediate } from "node:timers/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import fixture from "./offline-cancel.json" with { type: "json" };

for (const timing of fixture.resumeTiming) for (const enumeration of fixture.enumeration) test(`offline refill cancellation with resume ${timing} and client discovery ${enumeration}`, { timeout: 2000 }, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const fill = (await readFile(new URL("../../🪣️fill/🟨️.js", import.meta.url), "utf8")).replace("export async function", "async function");
  const base = "https://draw.example/";
  const { foreground, background } = fixture.paths;
  const content = new Map([[foreground, fixture.body.foreground], [background, fixture.body.background]]);
  const files = [...content].map(([path, value]) => ({ path, bytes: Buffer.byteLength(value), sha256: createHash("sha256").update(value).digest("hex") }));
  const requests = new Map<string, number>(), listeners = new Map<string, (event: unknown) => void>(), entries = new Map<string, Response>();
  const notices: string[] = [], aborted: string[] = [];
  let reached!: () => void, foregroundStarted!: () => void, releaseForeground!: () => void, releaseBackground!: () => void;
  const ready = new Promise<void>(resolve => { reached = resolve; });
  const foregroundReady = new Promise<void>(resolve => { foregroundStarted = resolve; });
  const heldForeground = new Promise<void>(resolve => { releaseForeground = resolve; });
  const heldBackground = new Promise<void>(resolve => { releaseBackground = resolve; });
  const current = { id: "requesting-tab", url: base, postMessage: (message: { type: string }) => { notices.push(message.type); } };
  const self = {
    location: { href: base + "semio-offline.js" },
    registration: { update: async () => {} },
    clients: { matchAll: async () => {
      if (enumeration === "refused") throw new Error("Cannot list clients");
      return [{ ...current }];
    } },
    addEventListener: (name: string, handler: (event: unknown) => void) => listeners.set(name, handler),
  };
  new Script("const RELEASE = " + JSON.stringify({ files }) + ";\n" + fill + "\n" + script).runInNewContext({
    self, URL, Headers, Blob, Response, AbortController, setTimeout, clearTimeout, Uint8Array, crypto, console: { warn() {} },
    caches: { open: async () => ({ match: async (key: string) => entries.get(key)?.clone(), put: async (key: string, response: Response) => { entries.set(key, response); } }) },
    fetch: async (url: string, { signal }: { signal: AbortSignal }) => {
      const path = new URL(url).pathname.slice(1);
      const count = (requests.get(path) ?? 0) + 1;
      requests.set(path, count);
      if (requests.size === 2) reached();
      if (path === foreground && count === 2) foregroundStarted();
      const hold = path === foreground ? heldForeground : heldBackground;
      if (path === foreground || count === 1) await new Promise<void>((resolve, reject) => {
        signal.addEventListener("abort", () => { aborted.push(`${path}:${count}`); reject(signal.reason); }, { once: true });
        hold.then(resolve);
      });
      return new Response(content.get(path));
    },
  });
  const dispatch = (name: string, event: object) => {
    let task: Promise<any> | undefined;
    listeners.get(name)!({ ...event, waitUntil: (work: Promise<any>) => { task = work; }, respondWith: (work: Promise<any>) => { const lifetime = task; task = work.then(async response => { await lifetime; return response; }); } });
    return task;
  };
  const initial = dispatch("message", { data: fixture.messages.start, source: current });
  let foregroundTask: Promise<Response> | undefined, joined: Promise<void> | undefined, foreign: Promise<void> | undefined;
  try {
    await ready;
    await setImmediate();
    assert.ok(notices.includes("semio.rest-started"), "the download is visible before response bytes arrive");
    const joinedNotices: string[] = [], foreignNotices: string[] = [];
    joined = dispatch("message", {
      data: fixture.messages.start,
      source: { url: base + "other-tab", postMessage: (message: { type: string }) => joinedNotices.push(message.type) },
    });
    foreign = dispatch("message", {
      data: fixture.messages.start,
      source: { url: "https://separate.example/other-tab", postMessage: (message: { type: string }) => foreignNotices.push(message.type) },
    });
    await setImmediate();
    assert.deepEqual(joinedNotices, ["semio.rest-started"]);
    assert.deepEqual(foreignNotices, []);
    assert.equal(notices.filter(x => x === "semio.rest-started").length, 1);
    foregroundTask = dispatch("fetch", { request: new Request(base + foreground) });
    await foregroundReady;
    assert.deepEqual(aborted, [`${foreground}:1`], "foreground takeover aborts the unverified low-priority flight");
    const cancelled = dispatch("message", { data: fixture.messages.cancel, source: current });
    assert.ok(cancelled, "the current worker owns the cancellation acknowledgement");
    const queuedResume = timing === "before acknowledgement" ? dispatch("message", { data: fixture.messages.resume, source: current }) : undefined;
    await Promise.all([cancelled, initial, joined, foreign]);
    assert.deepEqual(aborted, [`${foreground}:1`, `${background}:1`], "pause aborts only the remaining offline transfer");
    assert.equal(notices.filter(x => x === fixture.messages.paused.type).length, 1);
    assert.equal(joinedNotices.filter(x => x === fixture.messages.paused.type).length, 1);
    assert.deepEqual(foreignNotices, []);
    assert.ok(!notices.includes("semio.ready"));
    if (!queuedResume) {
      await dispatch("message", { data: { ...fixture.messages.start, reconnected: true } });
      assert.equal(requests.get(background), 1);
    }
    releaseForeground();
    assert.equal(await (await foregroundTask)!.text(), fixture.body.foreground);
    await (queuedResume ?? dispatch("message", { data: fixture.messages.resume, source: current }));
    assert.equal(requests.get(foreground), 2);
    assert.equal(requests.get(background), 2);
    assert.equal(entries.size, 2);
    for (const [path, value] of content) {
      const entry = files.find(file => file.path === path)!;
      const key = new URL(`__semio/${entry.sha256}/${entry.bytes}`, base).href;
      const data = await entries.get(key)!.clone().arrayBuffer();
      assert.equal(createHash("sha256").update(Buffer.from(data)).digest("hex"), entry.sha256);
      assert.equal(Buffer.from(data).toString(), value);
    }
    assert.equal(notices.filter(x => x === "semio.ready").length, 1);
  } finally { releaseForeground(); releaseBackground(); await Promise.all([initial, foregroundTask, joined, foreign]); }
});
