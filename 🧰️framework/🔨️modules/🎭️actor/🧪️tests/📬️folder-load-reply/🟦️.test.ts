/** 🧪️ Routes the folder receipts shared with the native ingress away from ordinary app replies. */
import { expect, test } from "bun:test";
import fixture from "../../../../🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress/🧪️tests/🧫️fixtures/📬️folder-load-wire/🔣️.json";
import { leftoverShellInvocationFrames, shellFolderArchiveReplyBytes, shellFrameBytes, shellMessageKind } from "../../🖼️wire-turn/🔖️turn-result/🟦️.ts";

test("the shell retains folder replies for the owning instance", () => {
  for (const { key, wireHex } of fixture.replies) {
    const bytes = Uint8Array.from(Buffer.from(wireHex, "hex"));
    const effect = { tag: "send-message", val: { target: { tag: "shell", val: key.instance }, payload: bytes } };
    expect(shellMessageKind(effect, key.instance)).toBe("folder-archive-reply");
    expect(shellFolderArchiveReplyBytes(effect, key.instance)).toBe(bytes);
    expect(shellFrameBytes(effect, key.instance)).toBeNull();
    expect(shellFolderArchiveReplyBytes(effect, key.instance + 1)).toBeNull();
    expect(leftoverShellInvocationFrames([effect], () => ({ Invocation: true }))).toEqual([]);
  }
});

test("an ordinary app frame still travels on the app lane", () => {
  const instance = fixture.replies[0].key.instance;
  const bytes = Uint8Array.of(0, 1, 0);
  const effect = { tag: "send-message", val: { target: { tag: "shell", val: instance }, payload: bytes } };
  expect(shellMessageKind(effect, instance)).toBe("app-frame");
  expect(shellFrameBytes(effect, instance)).toBe(bytes);
  expect(shellFolderArchiveReplyBytes(effect, instance)).toBeNull();
});
