import { expect, test } from "bun:test";
import cases from "./snapshot-recovery.json";
import { applySnapshotToSession } from "./🟦️.ts";

test("rejected snapshots preserve selection and camera until recovery", () => {
  const applied: string[] = []; let accepted = true;
  const session = { loadBoardSnapshotJson: (snapshot: string) => { if (accepted) applied.push(snapshot); return accepted; }, setSelectionIdsJson: () => applied.push("selection"), setCamera: () => applied.push("camera") };
  for (const row of cases) {
    accepted = row.accepted;
    const before = [...applied];
    expect(applySnapshotToSession(session as never, { snapshotJson: row.snapshot, selectionJson: "[]", cameraJson: "{\"x\":0,\"y\":0,\"zoom\":1}" } as never)).toBe(row.accepted);
    if (!row.accepted) expect(applied).toEqual(before);
  }
  expect(applied).toEqual(["valid","selection","camera","corrected","selection","camera"]);
});
