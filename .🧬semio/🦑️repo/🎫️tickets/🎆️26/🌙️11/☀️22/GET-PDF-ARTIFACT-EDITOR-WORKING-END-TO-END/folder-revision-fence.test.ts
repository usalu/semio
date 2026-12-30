import { test, expect } from "bun:test";
import { FolderArchiveCustodyError } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress/🟦️.ts";
import { FolderArchivePersistenceV1, FolderReadBackRouteV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
test("a newer folder revision revokes the active load before publication", async () => {
  const route = new FolderReadBackRouteV1<string>(new FolderArchivePersistenceV1(async () => {}));
  let started!: () => void, release!: () => void;
  const entered = new Promise<void>(resolve => { started = resolve; });
  const blocked = new Promise<void>(resolve => { release = resolve; });
  let firstCurrent: (() => boolean) | undefined; const published: string[] = [], detached: string[] = [];
  const ports: any = { merge: async () => ({ kind: "merged", merged: 0, ahead: 0 }), cancelled: () => false, loading: () => false, rest: async () => false, detach: async () => { detached.push("detached"); }, history: async () => {}, refresh: async () => {}, load: async (value: string, _unchanged: unknown, current: () => boolean) => { if (value === "first") { firstCurrent = current; started(); await blocked; if (!current()) throw new Error("superseded"); } if (current()) published.push(value); return current(); } };
  const first = route.archive("first", () => true, ports, { revision: 1, archive: async () => "first" });
  await entered;
  const second = route.archive("second", () => true, ports, { revision: 2, archive: async () => "second" });
  expect(firstCurrent!()).toBe(false);
  release();
  expect(await first).toBe("superseded");
  expect(await second).toBe("held");
  expect(published).toEqual(["second"]);
  expect(detached).toEqual([]);
});

test("supersession does not hide an unsettled page receiver", async () => {
  const route = new FolderReadBackRouteV1<string>(new FolderArchivePersistenceV1(async () => {}));
  let started!: () => void, release!: () => void;
  const entered = new Promise<void>(resolve => { started = resolve; }), blocked = new Promise<void>(resolve => { release = resolve; });
  const detached: string[] = [];
  const ports: any = { merge: async () => ({ kind: "merged", merged: 0, ahead: 0 }), cancelled: () => false, custodyUnresolved: (error: unknown) => error instanceof FolderArchiveCustodyError, loading: () => false, rest: async () => false, detach: async (cause: any) => { detached.push(cause.kind); }, history: async () => {}, refresh: async () => {}, load: async () => { started(); await blocked; throw new FolderArchiveCustodyError([]); } };
  const first = route.archive("first", () => true, ports, { revision: 1, archive: async () => "first" });
  await entered;
  const second = route.archive("second", () => true, ports, { revision: 2, archive: async () => "second" });
  release();
  expect(await first).toBe("detached");
  expect(await second).toBe("superseded");
  expect(detached).toEqual(["failed"]);
});
