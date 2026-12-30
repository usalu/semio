import { createCanvasPointerGestureLane } from "./../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/👆️pointer-lane/🟦️.ts";
import { expect, test } from "bun:test";
import { archiveDeclaresByteFilesV1, inspectPortableArchiveV1, inspectArchiveByteReferencesV1, PortableArchiveReadbackErrorV1 } from "./../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/📦️archive-byte-references/🟦️.ts";
import { noteAuthorUtilityIntentV1, noteAuthorUtilityV1, utilityAnswerIsOvertakenV1 } from "./../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️requested-utility/🙋️author-choice/🟦️.ts";

import { RELEASE_MARK_V1, noteCanvasReleaseV1, toolChoiceV1 } from "./../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧰️tool-choice/🟦️.ts";

test("portable export reads back even without external byte files", async () => {
  const events: string[] = [];
  const handle = { createApp: async () => { events.push("create"); return 8; }, loadAppDocumentArchive: async () => { events.push("load"); }, destroyApp: async () => { events.push("destroy"); } };
  const app = { id: "forms", commands: [] }, archive = { members: [] }, control = { signal: new AbortController().signal };
  expect(archiveDeclaresByteFilesV1(app as never)).toBe(false);
  expect(await inspectArchiveByteReferencesV1(handle as never, app as never, archive as never, control)).toEqual([]);
  expect(await inspectPortableArchiveV1(handle as never, app as never, archive as never, control)).toEqual([]);
  expect(events).toEqual(["create", "load", "destroy"]);
});

test("readback refusal has a distinct error and always destroys the instance", async () => {
  let destroyed = false;
  const handle = { createApp: async () => 1, loadAppDocumentArchive: async () => { throw Error("bad archive"); }, destroyApp: async () => { destroyed = true; } };
  await expect(inspectPortableArchiveV1(handle as never, { id: "forms", commands: [] } as never, { members: [] } as never, { signal: new AbortController().signal })).rejects.toBeInstanceOf(PortableArchiveReadbackErrorV1);
  expect(destroyed).toBe(true);
});

test("a queued old key cannot outrun a later key intent", () => {
  const shell = {};
  const first = noteAuthorUtilityIntentV1(shell, "plan");
  const second = noteAuthorUtilityIntentV1(shell, "plan");
  expect(second).toBeGreaterThan(first);
  noteAuthorUtilityV1(shell, "plan", 4, second);
  noteAuthorUtilityV1(shell, "plan", 3, first);
  expect(utilityAnswerIsOvertakenV1(shell, "plan", 3)).toBe(true);
  expect(utilityAnswerIsOvertakenV1(shell, "plan", 4)).toBe(false);
});

test("physical release order and authored key intent share one clock", () => {
 const shell = {};
 const releasedBefore = toolChoiceV1.released();
 const chosen = noteAuthorUtilityIntentV1(shell, "plan");
 noteAuthorUtilityV1(shell, "plan", 7, chosen);
 noteCanvasReleaseV1(shell, 8, releasedBefore);
 expect(utilityAnswerIsOvertakenV1(shell, "plan", 8)).toBe(true);
 const releasedAfter = toolChoiceV1.released();
 noteCanvasReleaseV1(shell, 6, releasedAfter);
 expect(utilityAnswerIsOvertakenV1(shell, "plan", 6)).toBe(false);
});

test("canvas pointer up carries the private physical release mark", async () => {
 const sent: { action: string; args: Record<PropertyKey, unknown> }[] = [];
 const lane = createCanvasPointerGestureLane((action, args) => { sent.push({ action, args: args ?? {} }); }, () => ({width: 20, height: 20}));
 const keys = {shift:false,ctrl:false,meta:false,alt:false}, sample = [1,2,keys,1,2] as const, extra = {...keys,width:20,height:20};
 lane.begin(1, sample, extra);
 lane.end(sample, {...extra, release: 91} as never);
 await Promise.resolve(); await Promise.resolve();
 const up = sent.find(item => item.action === "canvasPointerUp");
 expect(up?.args[RELEASE_MARK_V1]).toBe(91);
 expect(JSON.stringify(up?.args)).not.toContain("91");
});
