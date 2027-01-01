import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { test } from "node:test";
import { gzipSync } from "node:zlib";
import { fillReleaseV1 } from "../../🪣️fill/🟨️.js";
import fixture from "./release-aliases.json" with { type: "json" };

const base = new URL("https://draw.example/");
const payload = Buffer.from(fixture.body);
const identity = (bytes: Uint8Array) => ({ bytes: bytes.byteLength, sha256: createHash("sha256").update(bytes).digest("hex") });
const files = fixture.paths.map(path => ({ path, ...identity(payload) }));

function setup(response: (path: string) => Response) {
  const requests: string[] = [], writes: Response[] = [], progress: number[] = [];
  return {
    requests, writes, progress,
    options: {
      base,
      store: { match: async () => undefined, put: async (_key: string, value: Response) => { writes.push(value); } },
      progress: ({ done }: { done: number }) => { progress.push(done); },
      fetchFile: async (url: string) => {
        const path = new URL(url).pathname.slice(1);
        requests.push(path);
        return response(path);
      },
    },
  };
}

test("concurrent release lanes fetch and publish identical aliases once", async () => {
  const run = setup(() => new Response(fixture.body));
  const result = await fillReleaseV1({ files }, run.options);
  assert.deepEqual(run.requests, fixture.paths.slice(0, 1));
  assert.equal(run.writes.length, 1);
  assert.equal(await run.writes[0]!.text(), fixture.body);
  assert.equal(result.total, payload.length * files.length);
  assert.equal(run.progress.at(-1), result.total);
});

test("missing and corrupt alias responses fall through to a verified alias", async () => {
  const run = setup(path => {
    if (path === fixture.paths[0]) return new Response(null, { status: fixture.status });
    return new Response(path === fixture.paths[1] ? fixture.corrupt : fixture.body);
  });
  const result = await fillReleaseV1({ files }, run.options);
  assert.deepEqual(run.requests, fixture.paths);
  assert.equal(run.writes.length, 1);
  assert.equal(await run.writes[0]!.text(), fixture.body);
  assert.ok(run.progress.every((count, i) => count >= (run.progress[i - 1] ?? 0) && count <= result.total));
  assert.equal(run.progress.at(-1), result.total);
});

test("an available verified alias recovers a transient HTTP refusal", async () => {
  for (const status of fixture.httpFallback.paths) {
    const run = setup(path => path === fixture.paths[0] ? new Response(null, { status }) : new Response(fixture.body));
    const result = await fillReleaseV1({ files }, run.options);
    assert.deepEqual(run.requests, fixture.paths.slice(0, 2), String(status));
    assert.deepEqual(await Promise.all(run.writes.map(response => response.text())), [fixture.body]);
    assert.equal(run.progress.at(-1), result.total);
  }
});

test("authorization and rate-limit responses stop the alias group", async () => {
  for (const status of fixture.httpFallback.stop) {
    const run = setup(path => path === fixture.paths[0] ? new Response(null, { status }) : new Response(fixture.body));
    await assert.rejects(fillReleaseV1({ files }, run.options), new RegExp("release.fetch-failed " + status));
    assert.deepEqual(run.requests, fixture.paths.slice(0, 1));
    assert.equal(run.writes.length, 0);
  }
});

test("different decoded identities do not share a transfer", async () => {
  const encoded = identity(gzipSync(payload));
  const alternatives = fixture.alternateBodies.map(body => identity(Buffer.from(body)));
  const run = setup(path => new Response(fixture.alternateBodies[fixture.paths.indexOf(path)]));
  await fillReleaseV1({ files: files.slice(0, 2).map((file, i) => ({ ...file, ...encoded, content: alternatives[i] })) }, run.options);
  assert.deepEqual(run.requests, fixture.paths.slice(0, 2));
  assert.deepEqual(await Promise.all(run.writes.map(response => response.text())), fixture.alternateBodies);
});

test("a cache write failure does not consume another alias transfer", async () => {
  const run = setup(() => new Response(fixture.body));
  const failure = new Error("cache refused");
  run.options.store.put = async () => { throw failure; };
  await assert.rejects(fillReleaseV1({ files }, run.options), failure);
  assert.deepEqual(run.requests, fixture.paths.slice(0, 1));
});

test("a cancelled publication does not deliver a verified response to its caller", async () => {
  const run = setup(() => new Response(fixture.body));
  const stop = new AbortController();
  let wrote!: () => void, finish!: () => void, delivered = 0;
  const entered = new Promise<void>(resolve => { wrote = resolve; });
  const held = new Promise<void>(resolve => { finish = resolve; });
  run.options.store.put = async () => { wrote(); await held; };
  const task = fillReleaseV1({ files }, {
    ...run.options, signal: stop.signal,
    onVerified: () => { delivered++; },
  });
  const outcome = assert.rejects(task, { name: "AbortError" });
  await entered;
  stop.abort();
  finish();
  await outcome;
  assert.equal(delivered, 0);
});


test("an equivalent foreground alias reuses verified bytes while the startup cache write is pending", async () => {
  const aliases = fixture.verifiedOverlap.map(alias => ({ ...alias, ...identity(payload) }));
  const run = setup(() => new Response(fixture.body));
  const flights = new Map();
  let started!: () => void, finish!: () => void;
  const entered = new Promise<void>(resolve => { started = resolve; });
  const held = new Promise<void>(resolve => { finish = resolve; });
  const published = run.options.store.put;
  run.options.store.put = async (key, response) => {
    started();
    await held;
    return published(key, response);
  };
  const first = fillReleaseV1({ files: [aliases[0]!] }, { ...run.options, flights });
  await entered;
  const observed: Response[] = [];
  let available!: () => void;
  const joined = new Promise<void>(resolve => { available = resolve; });
  const second = fillReleaseV1({ files: [aliases[1]!] }, {
    ...run.options, flights,
    onAvailable: (_file, fresh) => { observed.push(fresh()); available(); },
    onVerified: (_file, fresh) => observed.push(fresh()),
  });
  await joined;
  finish();
  await Promise.all([first, second]);
  assert.deepEqual(run.requests, [aliases[0]!.path]);
  assert.equal(run.writes.length, 1);
  assert.deepEqual(observed.map(item => item.headers.get("content-type")), [aliases[1]!.mime, aliases[1]!.mime]);
  assert.deepEqual(await Promise.all(observed.map(item => item.text())), [fixture.body, fixture.body]);
  assert.equal(flights.size, 0);
});


test("stored decoded bytes match only releases that admit that exact representation", async () => {
  const values = new Map<string, Response>();
  const compressed = identity(gzipSync(payload));
  const alternatives = fixture.alternateBodies.map(body => identity(Buffer.from(body)));
  const variants = files.slice(0, 2).map((file, i) => ({ ...file, ...compressed, content: alternatives[i] }));
  const run = setup(path => new Response(fixture.alternateBodies[fixture.paths.indexOf(path)]));
  const store = {
    match: async (key: string) => values.get(key)?.clone(),
    put: async (key: string, value: Response) => { values.set(key, value); },
  };
  for (const file of variants) await fillReleaseV1({ files: [file] }, { ...run.options, store });
  assert.deepEqual(run.requests, fixture.paths.slice(0, 2));
  assert.deepEqual(await Promise.all([...values.values()].map(response => response.text())), fixture.alternateBodies);
});

test("repacking an unchanged decoded asset reuses its verified bytes", async () => {
  const first = identity(gzipSync(payload, { level: 1 }));
  const second = identity(gzipSync(payload, { level: 9 }));
  assert.notEqual(first.sha256, second.sha256);
  const variants = [first, second].map((encoded, i) => ({ path: fixture.paths[i]!, ...encoded, content: identity(payload) }));
  const values = new Map<string, Response>();
  const store = {
    match: async (key: string) => values.get(key)?.clone(),
    put: async (key: string, value: Response) => { values.set(key, value); },
  };
  const run = setup(() => new Response(payload));
  for (const file of variants) await fillReleaseV1({ files: [file] }, { ...run.options, store });
  assert.deepEqual(run.requests, [variants[0]!.path]);
  assert.deepEqual(await Promise.all([...values.values()].map(response => response.text())), [fixture.body]);
});
