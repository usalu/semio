import { expect, test } from "vitest";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import nested from "../../../../../🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/📦️archive-byte-references/🧪️tests/members.json";
import { inspectWgpuPortableArchiveV1 } from "./portable-archive.ts";

const archive = { parent_pack: Uint8Array.of(1), parent_spr: Uint8Array.of(2), members: [] };

test("reopens the exact archive and retires the disposable WGPU app", async () => {
  const calls: string[] = [], signal = new AbortController().signal;
  const handle = {
    createApp: async () => { calls.push("create"); return 37; },
    destroyApp: async () => { calls.push("destroy"); },
    loadAppDocumentArchive: async (_id: number, value: typeof archive) => { expect(value).toEqual(archive); calls.push("load"); },
    readDecodedState: async () => { throw new Error("unexpected reference query"); },
  };
  expect(await inspectWgpuPortableArchiveV1(handle, { id: "editor" }, encodeDocumentArchiveBytes(archive), signal)).toEqual([]);
  expect(calls).toEqual(["create", "load", "destroy"]);
});

test("retires the disposable app when archive loading is cancelled", async () => {
  const controller = new AbortController(), calls: string[] = [];
  const handle = {
    createApp: async () => 37,
    destroyApp: async () => { calls.push("destroy"); },
    loadAppDocumentArchive: async () => { controller.abort(); },
    readDecodedState: async () => null,
  };
  await expect(inspectWgpuPortableArchiveV1(handle, { id: "editor" }, encodeDocumentArchiveBytes(archive), controller.signal)).rejects.toThrow();
  expect(calls).toEqual(["destroy"]);
});


test("inspects every nested member and returns its referenced byte files", async () => {
  const calls: string[] = [];
  const handle = {
    createApp: async () => 37,
    destroyApp: async () => { calls.push("destroy"); },
    loadAppDocumentArchive: async () => { calls.push("load"); },
    readDecodedState: async (_instance: number, query: unknown) => { expect(query).toEqual({ part: "archive-byte-references-v2" }); calls.push("query"); return nested.receipt; },
  };
  const app = { id: "editor", commands: [{ args: [{ id: "fileReferenceAbove", schema: { max: 750000 } }] }] };
  const lines = await inspectWgpuPortableArchiveV1(handle, app as never, encodeDocumentArchiveBytes(nested.archive), new AbortController().signal);
  expect(lines.join(",")).toContain("a".repeat(64));
  expect(lines.join(",")).toContain("b".repeat(64));
  expect(calls).toEqual(["load", "query", "destroy"]);
});
