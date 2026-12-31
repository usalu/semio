import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { createBrowserDocumentWritersV1 } from "../🟦️.ts";
import vectors from "./🔣️.json" with { type: "json" };

test("releasing one opening keeps the writer reserved by another opening", async () => {
  const { key, epoch, attached, cancelled, successor } = vectors.provisional;
  const db = new Database(":memory:");
  let held: number | undefined;
  const tab = {
    claim: async () => ({ role: "editor" as const, epoch: held ??= epoch }),
    epoch: () => held,
    release: () => { held = undefined; },
  };
  const writers = createBrowserDocumentWritersV1(async () => tab);
  const ready = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  const owner = { handle: {}, instanceId: attached }, signal = new AbortController().signal;
  try {
    db.run("CREATE TABLE owners (id INTEGER PRIMARY KEY, epoch INTEGER NOT NULL)");
    const reserve = db.query("INSERT INTO owners VALUES (?, ?)");
    const release = db.query("DELETE FROM owners WHERE id = ?");
    const remaining = db.query<{ count: number }, [number]>("SELECT count(*) AS count FROM owners WHERE epoch = ?");
    const first = await writers.reserve(key, signal);
    reserve.run(cancelled, epoch);
    const second = await writers.reserve(key, signal);
    reserve.run(successor, epoch);
    const refusing = writers.open(key, owner, signal, async () => { ready.resolve(); await finish.promise; return null; });
    await ready.promise;
    const retired = first.release();
    finish.resolve();
    await refusing;
    await retired;
    release.run(cancelled);
    await writers.releaseIfUnused(tab, key, epoch);
    expect(remaining.get(epoch)?.count).toBe(1);
    expect(tab.epoch()).toBe(epoch);
    const binding = await writers.open(key, owner, signal, async binding => binding);
    reserve.run(attached, epoch);
    expect(binding?.epoch).toBe(epoch);
    await second.release();
    release.run(successor);
    expect(tab.epoch()).toBe(epoch);
    await writers.release(binding!);
    release.run(attached);
    expect(remaining.get(epoch)?.count).toBe(0);
    expect(tab.epoch()).toBeUndefined();
  } finally {
    finish.resolve();
    db.close();
  }
});

test("reopening waits for the previous writer release and accepts only the new binding", async () => {
  const { key, owner, firstEpoch, secondEpoch } = vectors.reopen;
  const db = new Database(":memory:");
  const started = Promise.withResolvers<void>();
  const finish = Promise.withResolvers<void>();
  const claims: number[] = [];
  let epoch: number | undefined;
  let visits = 0;
  const tab = {
    async claim() {
      epoch ??= claims.length ? secondEpoch : firstEpoch;
      claims.push(epoch);
      return { role: "editor" as const, epoch };
    },
    epoch: () => epoch,
    release: () => { epoch = undefined; },
  };
  const writers = createBrowserDocumentWritersV1(async () => {
    if (++visits === 2) {
      started.resolve();
      await finish.promise;
    }
    return tab;
  });
  const program = { handle: {}, instanceId: owner };
  const signal = new AbortController().signal;
  try {
    db.run("CREATE TABLE writer (key TEXT PRIMARY KEY, epoch INTEGER NOT NULL)");
    db.run("INSERT INTO writer VALUES (?, ?)", [key, firstEpoch]);
    const first = await writers.open(key, program, signal, async binding => binding);
    expect(first?.epoch).toBe(firstEpoch);
    const released = writers.release(first!);
    await started.promise;
    const reopened = writers.open(key, program, signal, async binding => binding);
    expect(claims).toEqual([firstEpoch]);
    db.run("DELETE FROM writer WHERE key = ? AND epoch = ?", [key, firstEpoch]);
    finish.resolve();
    await released;
    const second = await reopened;
    if (second === null) throw new Error("reopened writer was refused");
    expect(second.epoch).toBe(secondEpoch);
    expect(claims).toEqual([firstEpoch, secondEpoch]);
    db.run("INSERT INTO writer VALUES (?, ?)", [key, secondEpoch]);
    await writers.release(first!);
    expect(db.run("DELETE FROM writer WHERE key = ? AND epoch = ?", [key, firstEpoch]).changes).toBe(0);
    expect(writers.binding(key, program)).toBe(second);
    await writers.release(second);
  } finally {
    finish.resolve();
    db.close();
  }
});

test.each(vectors.cases)("refuses a competing entry while finishing $name", async ({ owner, first, second, commit }) => {
  const db = new Database(":memory:");
  db.run("CREATE TABLE writers (owner INTEGER PRIMARY KEY, entry TEXT NOT NULL)");
  const reserve = db.query("INSERT OR IGNORE INTO writers VALUES (?, ?)");
  expect(reserve.run(owner, first).changes).toBe(1);
  expect(reserve.run(owner, second).changes).toBe(0);
  const epochs = new Map<string, number>();
  const granted: string[] = [];
  const tab = {
    async claim(key: string) {
      granted.push(key);
      const epoch = granted.length;
      epochs.set(key, epoch);
      return { role: "editor" as const, epoch };
    },
    epoch: (key: string) => epochs.get(key),
    release: (key: string) => { epochs.delete(key); },
  };
  let refused = 0;
  const writers = createBrowserDocumentWritersV1(async () => tab, () => { refused++; });
  const program = { handle: {}, instanceId: owner };
  const signal = new AbortController().signal;
  const entered = Promise.withResolvers<void>();
  const finish = Promise.withResolvers<void>();
  const pending = writers.open(first, program, signal, async binding => {
    entered.resolve();
    await finish.promise;
    return commit ? binding : null;
  });
  try {
    await entered.promise;
    await expect(writers.open(second, program, signal, async binding => binding)).rejects.toThrow("browser-document.other-entry");
    expect(refused).toBe(1);
    expect(granted).toEqual([first]);
    const otherOwner = { handle: program.handle, instanceId: owner + 1 };
    expect(reserve.run(otherOwner.instanceId, second).changes).toBe(1);
    const admitted = await writers.open(second, otherOwner, signal, async binding => binding);
    expect(admitted?.key).toBe(second);
    if (admitted) await writers.release(admitted);
    db.run("DELETE FROM writers WHERE owner = ?", [otherOwner.instanceId]);
  } finally {
    finish.resolve();
    const held = await pending;
    if (held) await writers.release(held);
    db.run("DELETE FROM writers WHERE owner = ?", [owner]);
  }
  try {
    expect(reserve.run(owner, second).changes).toBe(1);
    const admitted = await writers.open(second, program, signal, async binding => binding);
    expect(admitted?.key).toBe(second);
    expect(granted).toEqual([first, second, second]);
    if (admitted) await writers.release(admitted);
    expect(epochs.size).toBe(0);
  } finally {
    db.close();
  }
});

test("recovery transfers only the exact live binding and retains the epoch", async () => {
  const { key, other, epoch, previous, successor } = vectors.recovery;
  const db = new Database(":memory:");
  db.run("CREATE TABLE claims (entry TEXT PRIMARY KEY, epoch INTEGER NOT NULL, owner INTEGER NOT NULL)");
  db.run("INSERT INTO claims VALUES (?, ?, ?)", [key, epoch, previous]);
  let held: number | undefined = epoch;
  let claims = 0;
  let releases = 0;
  const tab = {
    async claim() { claims++; return { role: "editor" as const, epoch }; },
    epoch: (entry: string) => entry === key ? held : undefined,
    release: () => { releases++; held = undefined; },
  };
  const writers = createBrowserDocumentWritersV1(async () => tab);
  const oldOwner = { handle: {}, instanceId: previous };
  const newOwner = { handle: {}, instanceId: successor };
  const old = await writers.open(key, oldOwner, new AbortController().signal, async binding => binding);
  expect(old).not.toBeNull();
  if (!old) throw new Error("missing binding");
  expect(await writers.rebind({ ...old }, oldOwner, newOwner, async binding => binding)).toBeNull();
  expect(await writers.rebind(old, newOwner, newOwner, async binding => binding)).toBeNull();
  expect(await writers.rebind(old, oldOwner, newOwner, async () => null)).toBeNull();
  expect(writers.binding(key, oldOwner)).toBe(old);
  expect(held).toBe(epoch);
  const entered = Promise.withResolvers<void>();
  const finish = Promise.withResolvers<void>();
  const pending = writers.rebind(old, oldOwner, newOwner, async binding => {
    entered.resolve();
    await finish.promise;
    return binding;
  });
  await entered.promise;
  await expect(writers.open(other, newOwner, new AbortController().signal, async binding => binding)).rejects.toThrow("browser-document.other-entry");
  finish.resolve();
  const result = await pending;
  expect(result?.adopted).toBe(true);
  expect(result?.receipt).not.toBe(old);
  expect(result?.receipt).toEqual(old);
  db.run("UPDATE claims SET owner = ? WHERE entry = ? AND epoch = ? AND owner = ?", [successor, key, epoch, previous]);
  await writers.release(old);
  expect(db.query("SELECT entry, epoch, owner FROM claims").get()).toEqual({ entry: key, epoch: held, owner: successor });
  if (result === null) throw new Error("replacement writer was refused");
  expect(writers.binding(key, newOwner)).toBe(result.receipt);
  expect(claims).toBe(1);
  expect(releases).toBe(0);
  if (result) await writers.release(result.receipt);
  expect(releases).toBe(1);
  db.close();
});

test("recovery returns the receipt if its epoch is lost while attaching", async () => {
  const { key, epoch, previous, successor } = vectors.recovery;
  let held: number | undefined = epoch;
  const tab = {
    async claim() { return { role: "editor" as const, epoch }; },
    epoch: () => held,
    release: () => { held = undefined; },
  };
  const writers = createBrowserDocumentWritersV1(async () => tab);
  const oldOwner = { handle: {}, instanceId: previous };
  const newOwner = { handle: {}, instanceId: successor };
  const old = await writers.open(key, oldOwner, new AbortController().signal, async binding => binding);
  if (!old) throw new Error("missing binding");
  const result = await writers.rebind(old, oldOwner, newOwner, async binding => { held = epoch + 1; return binding; });
  expect(result?.adopted).toBe(false);
  expect(result?.receipt.epoch).toBe(epoch);
  expect(writers.binding(key, newOwner).epoch).toBeUndefined();
  expect(writers.binding(key, oldOwner).epoch).toBeUndefined();
  if (result) await writers.release(result.receipt);
  expect(held).toBe(epoch + 1);
});
