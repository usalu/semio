import { expect, test } from "bun:test";
import { attachSignedTypedDownloadPorts } from "./signed.ts";

const origin = { receiver: 7, operation: "18446744073709551615", generation: "9007199254740993", sequence: 17, attempt: 9 };
const notification = { downloadTypedOperation: { filename: "drawing.svg", mimeType: "image/svg+xml", encoding: "identity", origin } };

test("attaches the same signed authority and preserves exact bytes and u64s", async () => {
  const calls: unknown[] = [];
  const mailbox = {};
  const [delivery] = attachSignedTypedDownloadPorts([notification], async (action, captured) => {
    calls.push([action, captured]);
    return { origin: captured, action, result: action === "read" ? { tag: "chunk", bytes: [0, 7, 255] } : { tag: "accepted" } };
  }, mailbox);
  const { port, origin: exact } = delivery.downloadTypedOperation;
  expect(exact).toEqual({ ...origin, operation: 0xffffffffffffffffn, generation: 9007199254740993n });
  expect(await port.read(exact)).toEqual({ tag: "chunk", val: new Uint8Array([0, 7, 255]) });
  expect(await port.retire(exact)).toBe("accepted");
  await port.drive();
  expect(calls).toEqual([["read", origin], ["retire", origin]]);
  await expect(port.retire({ ...exact, attempt: exact.attempt + 1 })).rejects.toThrow("typed-download.foreign-signed-origin");
  expect(calls).toHaveLength(2);
  expect(attachSignedTypedDownloadPorts([notification], async () => { throw new Error("duplicate request"); }, mailbox)).toEqual([]);
});

test("rejects a retirement outcome received on a read without treating it as EOF", async () => {
  const [delivery] = attachSignedTypedDownloadPorts([notification], async (action, captured) => ({ origin: captured, action, result: { tag: "accepted" } }), {});
  const { port, origin } = delivery.downloadTypedOperation;
  await expect(port.read(origin)).rejects.toThrow("typed-download.signed-read-outcome");
});
