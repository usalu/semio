import { expect, test } from "bun:test";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import fixture from "./folder-route.json" with { type: "json" };
import { savedFolderRouteV1 } from "./folder-route.ts";

const reference = { artifact_id: "a", artifact_kind: "k", standard: "s", subset: "u" };
test("saved archive selects its actual supported ingress before admission", async () => {
  for (const row of fixture.cases) {
    const members = Array.from({ length: row.members }, (_, ordinal) => ({ ordinal, reference, owner: { parent: reference, slot: "slot", child_id: String(ordinal) }, envelope_pack: [ordinal, 128, 255] }));
    const bytes = encodeDocumentArchiveBytes({ parent_pack: [0, 1, 255], parent_spr: [2, 128], members });
    const calls: string[] = [];
    const selection = savedFolderRouteV1(bytes, row.saved, async () => { calls.push("paged"); });
    expect(selection.folderLoad !== undefined).toBe(row.paged);
    expect(selection.archive.members).toHaveLength(row.members);
    expect(encodeDocumentArchiveBytes(selection.archive)).toEqual(bytes);
    if (selection.folderLoad) await selection.folderLoad(new AbortController().signal); else calls.push("typed");
    expect(calls).toEqual([row.paged ? "paged" : "typed"]);
  }
});
test("an invalid frame never receives an ingress route", () => {
  expect(() => savedFolderRouteV1(Uint8Array.of(1, 0, 0, 0, 42), true, async () => {})).toThrow();
});

test("paged admission failures propagate without a typed retry", async () => {
  const failure = new Error("custody unresolved"), calls: string[] = [];
  const bytes = encodeDocumentArchiveBytes({ parent_pack: [1], parent_spr: [2], members: [] });
  const route = savedFolderRouteV1(bytes, true, async () => { calls.push("paged"); throw failure; });
  await expect(route.folderLoad!(new AbortController().signal)).rejects.toBe(failure);
  expect(calls).toEqual(["paged"]);
});
