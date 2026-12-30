/** 🧾️ A history whose files cannot be listed never stops a write: the last readable list goes along with the shown state's, and the person is told once. */
import { describe, expect, it } from "vitest";
import { archiveByteFileLinesV1, byteReferenceLinesV1, onByteFilesUnlistedV1 } from "../../🟦️.ts";

const app = { id: "a", commands: [{ args: [{ id: "fileReferenceAbove", schema: { max: 750_000 } }] }], modes: [] } as never;
const archive = { parent_pack: [], parent_spr: [], members: [{}] } as never;

const root = (digit: string) => digit.repeat(64);
const signal = () => new AbortController().signal;
/** A guest whose history list works until it is refused; the shown state names `shown`. */
function guest() {
  const state = { refused: false, currentRefused: false, history: [root("a"), root("b")], shown: [root("a"), root("b")] };
  const handle = { readDecodedState: async (_: number, query: { part: string }) => {
    if (query.part === "current-byte-references-v1") {
      if (state.currentRefused) throw new Error("current-byte-references.unavailable");
      return { version: 1, generation: "1", incarnation: "1", revision: "0".repeat(64), references: [...state.shown].sort().map((hash) => byteReferenceLinesV1([{ root: hash, byteSize: 1 }])[0]!) };
    }
    if (state.refused) throw new Error("archive-byte-references.history-unavailable");
    return { version: 2, references: state.history.map((hash) => byteReferenceLinesV1([{ root: hash, byteSize: 1 }])[0]!), members: [{ ordinal: 0, reference: member.reference, owner: member.owner, references: [] }] };
  } } as never;
  return { state, handle };
}
const artifact = { artifact_id: "catalog", artifact_kind: "kit", standard: "s", subset: "any" };
const member = { ordinal: 0, reference: artifact, owner: { parent: artifact, slot: "catalog", child_id: "c" } };
const flat = { parent_pack: [], parent_spr: [], members: [member] } as never;
const named = (lines: readonly string[]) => [root("a"), root("b"), root("c")].filter((hash) => lines.some((line) => line.includes(hash))).map((hash) => hash[0]);

describe("the files a write names", () => {
  it("is written although the history cannot be read, never names fewer than before, and says so once", async () => {
    let told = 0;
    const stop = onByteFilesUnlistedV1(() => { told += 1; });
    const { state, handle } = guest();
    state.history = [root("a"), root("b")];
    const before = named(await archiveByteFileLinesV1(handle, app, 1, flat, signal()));
    state.refused = true;
    const lists = [];
    for (const shown of [[root("c")], []]) {
      state.shown = shown;
      lists.push(named(await archiveByteFileLinesV1(handle, app, 1, flat, signal())));
    }
    state.currentRefused = true;
    lists.push(named(await archiveByteFileLinesV1(handle, app, 1, flat, signal())));
    stop();
    expect([told, lists.every((list) => before.every((hash) => list.includes(hash))), lists.at(-1)!.length >= lists[0]!.length]).toEqual([1, true, true]);
  });

  it("is the exact list again once the guest can give it", async () => {
    const { state, handle } = guest();
    state.refused = true;
    await archiveByteFileLinesV1(handle, app, 2, flat, signal());
    state.refused = false;
    state.history = [root("c")];
    expect(named(await archiveByteFileLinesV1(handle, app, 2, flat, signal()))).toEqual(["c"]);
  });
});
