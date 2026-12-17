import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { freshForegroundPointersV1, withForegroundPromotionAdmissionV1 } from "../🎫️admission/🟦️.ts";
import { fixtureEntryV1, makeFixtureWorkspaceV1, testPolicyV1 } from "../../🧪️tests/🧫️fixtures/🟦️.ts";
import { sealedChangesV1, sealedEntryKeyV1, sealedEntryOfV1, sealedHashV1, sealedStoreDirectoryV1, sealedTreeOfCaptureV1, writeSealedFileV1 } from "../../🟦️.ts";
import cases from "./foreground-admission.json" with { type: "json" };

test.each(cases)("foreground admission $scenario", async row => {
  using oracle = new Database(":memory:");
  expect(oracle.query<{ peak: number; reservations: number }, [number, number, number]>(`
    SELECT CASE WHEN ?1 THEN 1 ELSE 2 END AS peak,
           CASE WHEN ?1 AND (?2 OR ?3) THEN 1 ELSE 2 END AS reservations
  `).get(+row.sameScope, +row.published, +row.cancel)).toEqual({ peak: row.peak, reservations: row.reservations });

  const root = makeFixtureWorkspaceV1();
  const controller = new AbortController();
  const leaderEntries = [fixtureEntryV1, "tool/helper.ts"];
  const followerEntries = row.sameScope ? [...leaderEntries].reverse() : ["tool/data.json"];
  const blocked = Promise.withResolvers<void>(), entered = Promise.withResolvers<void>();
  const followerQueued = Promise.withResolvers<void>();
  let active = 0, peak = 0, reservations = 0, published = false;
  const reserve = async (leader: boolean) => {
    reservations++;
    peak = Math.max(peak, ++active);
    try {
      if (leader) {
        entered.resolve();
        await blocked.promise;
        published = row.published;
      }
    } finally { active--; }
    return "reserved";
  };
  const wait = (leader: boolean) => withForegroundPromotionAdmissionV1(root, leader ? leaderEntries : followerEntries, {
    policy: testPolicyV1, signal: leader ? new AbortController().signal : controller.signal,
    since: Date.now(), demanding: false, waiting: () => followerQueued.resolve(),
  }, () => published ? "served" : undefined, () => reserve(leader));

  try {
    const leader = wait(true);
    await entered.promise;
    const follower = wait(false);
    const outcome = follower.catch(error => error);
    if (row.sameScope) {
      await Promise.race([followerQueued.promise, delay(1000).then(() => { throw Error("Follower did not wait for admission"); })]);
      expect(reservations).toBe(1);
      if (row.cancel) controller.abort();
    } else await follower;
    blocked.resolve();
    await leader;
    const result = await outcome;
    if (row.cancel) expect(result).toHaveProperty("name", "AbortError");
    else expect(result).toBe(row.published ? "served" : "reserved");
    expect({ peak, reservations, active }).toEqual({ peak: row.peak, reservations: row.reservations, active: 0 });
  } finally {
    blocked.resolve();
    rmSync(root, { recursive: true, force: true });
  }
});

test("foreground reuse requires authentic, fresh publications for every entry", () => {
  const root = makeFixtureWorkspaceV1();
  try {
    const paths = [fixtureEntryV1, "tool/helper.ts"];
    const published = paths.map(path => {
      const store = sealedEntryOfV1(root, path, testPolicyV1);
      const snapshot = JSON.stringify({ version: 1, root, entry: path, files: [{ fixture: path }] }), digest = sealedHashV1(snapshot);
      const loaderText = "export {};", loader = sealedHashV1(loaderText);
      const files = [{ path, sha256: sealedHashV1(readFileSync(join(root, path))) }];
      const tree = sealedTreeOfCaptureV1(root, files, { directories: [], observations: [] }, testPolicyV1);
      expect(tree).toBeDefined();
      const pointer = { version: 1, entry: path, digest, loader, bytes: Buffer.byteLength(snapshot), files: 1, promotedAtMs: Date.now(), previous: [] };
      const receipt = {
        version: 1, entry: path, digest, loader, createdAtMs: pointer.promotedAtMs, tree,
        changes: sealedChangesV1(undefined, files.map(file => [file.path, file.sha256])),
        validation: { syntaxFiles: 1, syntaxMilliseconds: 0, loadMilliseconds: 0 },
      };
      writeSealedFileV1(store.snapshot(digest), snapshot);
      writeSealedFileV1(store.loader(loader), loaderText);
      writeSealedFileV1(store.receipt(digest), JSON.stringify(receipt));
      writeSealedFileV1(store.pointer, JSON.stringify(pointer));
      return { store, pointer, snapshot, loaderText };
    });
    const read = () => freshForegroundPointersV1(root, paths, testPolicyV1)?.map(pointer => pointer.digest);
    const second = published[1]!;
    expect(read()).toEqual(published.map(row => row.pointer.digest));
    writeFileSync(second.store.snapshot(second.pointer.digest), second.snapshot.replace("fixture", "changed"));
    expect(read()).toBeUndefined();
    writeFileSync(second.store.snapshot(second.pointer.digest), second.snapshot);
    writeFileSync(second.store.loader(second.pointer.loader), "export const changed = true;");
    expect(read()).toBeUndefined();
    writeFileSync(second.store.loader(second.pointer.loader), second.loaderText);
    expect(read()).toBeDefined();
    writeFileSync(join(root, paths[1]!), "export const v = 'changed';");
    expect(read()).toBeUndefined();
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("an owner process exit releases the admission transaction", async () => {
  const root = makeFixtureWorkspaceV1();
  const paths = [fixtureEntryV1];
  const directory = join(sealedStoreDirectoryV1(root, testPolicyV1), "admission", sealedEntryKeyV1(JSON.stringify(paths)));
  mkdirSync(directory, { recursive: true });
  const lock = join(directory, "lock.sqlite");
  const owner = Bun.spawn([process.execPath, "-e", `
    import { Database } from "bun:sqlite";
    const db = new Database(${JSON.stringify(lock)});
    db.exec("BEGIN EXCLUSIVE");
    console.log("held");
    await Bun.sleep(20000);
  `], { stdout: "pipe" });
  try {
    const line = await owner.stdout.getReader().read();
    expect(new TextDecoder().decode(line.value).trim()).toBe("held");
    const waiting = Promise.withResolvers<void>();
    const follower = withForegroundPromotionAdmissionV1(root, paths, {
      policy: testPolicyV1, signal: AbortSignal.timeout(3000), since: Date.now(),
      demanding: false, waiting: () => waiting.resolve(),
    }, () => undefined, async () => "recovered");
    await Promise.race([waiting.promise, follower.then(() => { throw Error("Follower did not wait for the owner"); })]);
    owner.kill();
    await owner.exited;
    expect(await follower).toBe("recovered");
  } finally {
    owner.kill();
    await owner.exited;
    rmSync(root, { recursive: true, force: true });
  }
});
