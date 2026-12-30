import { expect, test } from "bun:test";
import Ajv from "ajv";
import { FolderArchivePersistenceV1, FolderReadBackRouteV1, type FolderReadBackPortsV1 } from "../🟦️.ts";
import cases from "./cases.json" with { type: "json" };

const retired = new Ajv().compile({ type: "array", items: { enum: ["merge", "load", "recover", "release"] } });

test.each(cases)("$id", async ({ phase, holding, expected }) => {
  const calls: string[] = [];
  let current = phase !== "before";
  const record = (operation: string) => { calls.push(operation); };
  const writes = new FolderArchivePersistenceV1(async () => record("write"));
  writes.suspend();
  await writes.published(false);
  const route = new FolderReadBackRouteV1<string>(writes, holding);
  const retire = () => { current = false; };
  const ports: FolderReadBackPortsV1<string> = {
    merge: async () => {
      record("merge");
      if (phase === "recover") return { kind: "unmergeable" };
      retire();
      if (phase === "failedMerge") throw Error("merge failed");
      return { kind: "merged", merged: 1, ahead: 1 };
    },
    load: async () => {
      record("load");
      retire();
      if (phase === "failedLoad") throw Error("load failed");
      return true;
    },
    recover: async () => {
      record("recover");
      retire();
      return () => record("release");
    },
    cancelled: () => false,
    detach: async () => record("detach"),
    history: async () => record("history"),
    refresh: async () => record("refresh"),
  };
  expect(await route.archive("stale", () => current, ports)).toBe("superseded");
  expect(retired(calls)).toBe(true);
  expect(calls).toEqual(expected);
  expect(writes.writable).toBe(false);
});
