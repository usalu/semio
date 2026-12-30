import { expect, test } from "bun:test";
import { releaseSessionBytesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🟠️close-document/🧹️release.ts";

import { GuestUnwrittenEditsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚑️guest-recovery/🟦️.ts";

test("releasing a retired browser document drops its bytes without changing captured recovery bytes", () => {
  const saved = new Uint8Array([19, 73]);
  const pending = new Uint8Array([8, 24]);
  const unwritten = new GuestUnwrittenEditsV1();
  unwritten.sent(pending);
  const captured = unwritten.messages();
  const entry: Parameters<typeof releaseSessionBytesV1>[0] = {
    heldArchive: saved, pending: [pending], pendingBytes: pending.byteLength, unwritten,
  };
  releaseSessionBytesV1(entry);
  releaseSessionBytesV1(entry);
  expect(entry.heldArchive).toBeUndefined();
  expect(entry.pending).toEqual([]);
  expect(entry.pendingBytes).toBe(0);
  expect(entry.unwritten).toBeUndefined();
  expect([...saved, ...pending, ...captured[0]!]).toEqual([19, 73, 8, 24, 8, 24]);
});
