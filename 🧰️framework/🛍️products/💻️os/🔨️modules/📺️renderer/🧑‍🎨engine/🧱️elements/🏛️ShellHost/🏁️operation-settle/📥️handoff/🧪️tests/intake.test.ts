import { expect, test } from "vitest";
import fixture from "./intake.json";
import { cancelFileIntakeV1, fileIntakeSnapshotV1, subscribeFileIntakeV1, trackFileIntakeV1, type FileIntakeRowV1 } from "../intake.ts";
import { readSelectedFilesBoundedV1 } from "../../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";

test("file intake mirrors the existing task, cancels once, and retires before handoff", async () => {
  const shell = {}, otherShell = {};
  const owner = new AbortController();
  let cancelCalls = 0;
  let finish!: () => void;
  const pending = new Promise<void>(resolve => { finish = resolve; });
  const work = trackFileIntakeV1(shell, { title: fixture.name, signal: owner.signal, cancel: () => { cancelCalls++; owner.abort(); } }, async report => {
    report(fixture.completed, fixture.total);
    await pending;
  });
  const row = fileIntakeSnapshotV1(shell)[0]!;
  expect(row).toMatchObject({ title: fixture.name, completed: fixture.completed, total: fixture.total, cancelling: false });
  expect(fileIntakeSnapshotV1(otherShell)).toEqual([]);
  expect(cancelFileIntakeV1(otherShell, row.id)).toBe(false);
  expect(owner.signal.aborted).toBe(false);
  expect(cancelFileIntakeV1(shell, row.id)).toBe(true);
  expect(cancelFileIntakeV1(shell, row.id)).toBe(false);
  expect(owner.signal.aborted).toBe(true);
  expect(cancelCalls).toBe(1);
  expect(fileIntakeSnapshotV1(shell)[0]!.cancelling).toBe(true);
  finish(); await work;
  expect(fileIntakeSnapshotV1(shell)).toEqual([]);
});

test("a refused intake removes its strip and preserves the original error", async () => {
  const shell = {};
  const owner = new AbortController();
  const failure = new Error("read refused");
  await expect(trackFileIntakeV1(shell, { title: fixture.name, signal: owner.signal, cancel: () => owner.abort() }, async () => { throw failure; })).rejects.toBe(failure);
  expect(fileIntakeSnapshotV1(shell)).toEqual([]);
});

test("keeps the original intake cancellable while actual data URL encoding is yielding", async () => {
  const { bytes, yieldBytes } = fixture.encoding;
  const source = Uint8Array.from({ length: bytes }, (_, index) => index % 251);
  const file = new File([source], fixture.name, { type: "application/octet-stream" });
  const shell = {}, otherShell = {};
  const owner = new AbortController();
  const states: FileIntakeRowV1[] = [];
  let reachedYield!: (row: FileIntakeRowV1) => void;
  const boundary = new Promise<FileIntakeRowV1>(resolve => { reachedYield = resolve; });
  const unsubscribe = subscribeFileIntakeV1(shell, () => {
    const row = fileIntakeSnapshotV1(shell)[0];
    if (!row) return;
    states.push(row);
    if (row.phase === "encoding" && row.completed === yieldBytes) reachedYield(row);
  });
  const start = (signalOwner: AbortController) => trackFileIntakeV1(shell, {
    title: fixture.name, signal: signalOwner.signal, cancel: () => signalOwner.abort(),
  }, (progress, preparation) => readSelectedFilesBoundedV1([file], "dataUrl", bytes, {
    signal: signalOwner.signal, progress, preparation,
  }));

  try {
    const first = start(owner);
    const row = await Promise.race([boundary, first.then(() => null)]);
    expect(row).toMatchObject({ phase: "encoding", completed: yieldBytes, total: bytes });
    expect(states).toEqual(expect.arrayContaining([
      expect.objectContaining({ phase: "reading", completed: bytes, total: bytes, id: row!.id }),
      expect.objectContaining({ phase: "preparing", completed: 0, total: null, id: row!.id }),
      expect.objectContaining({ phase: "encoding", completed: 0, total: bytes, id: row!.id }),
    ]));
    expect(fileIntakeSnapshotV1(otherShell)).toEqual([]);
    expect(cancelFileIntakeV1(shell, row!.id)).toBe(true);
    await expect(first).rejects.toMatchObject({ name: "AbortError" });
    expect(fileIntakeSnapshotV1(shell)).toEqual([]);

    const [opened] = await start(new AbortController());
    expect(opened.contents).toBe(`data:application/octet-stream;base64,${Buffer.from(source).toString("base64")}`);
    expect(fileIntakeSnapshotV1(shell)).toEqual([]);
  } finally { unsubscribe(); }
});
