import { expect, it } from "vitest";
import { createPublicationJoin } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️document-publication/🟦️.ts";
const token = { receiver: 1, operation: 2n, generation: 3n, sequence: 4, attempt: 1 };
it("distinguishes publication join outcomes without changing admission", async () => {
  const absent = createPublicationJoin(); absent.bind(token);
  expect(await absent.wait(undefined, 0)).toBe(false); expect(absent.failureReason()).toBe("terminal-timeout");
  const missing = createPublicationJoin(); missing.bind(token); missing.terminal(token, {kind:"one", sequence:4, attempt:1});
  expect(await missing.wait(undefined, 0)).toBe(false); expect(missing.failureReason()).toBe("effect-timeout-not-seen");
  const pending = createPublicationJoin(); pending.bind(token); pending.terminal(token, {kind:"one", sequence:4, attempt:1}); pending.candidate(token, "claim-pending");
  expect(await pending.wait(undefined, 0)).toBe(false); expect(pending.failureReason()).toBe("effect-timeout-claim-pending");
  const failed = createPublicationJoin(); failed.bind(token); failed.terminal(token, {kind:"one", sequence:4, attempt:1}); failed.effect(token)(false);
  expect(await failed.wait()).toBe(false); expect(failed.failureReason()).toBe("effect-failed");
  const good = createPublicationJoin(); good.bind(token); good.terminal(token, {kind:"one", sequence:4, attempt:1}); good.effect(token)(true);
  expect(await good.wait()).toBe(true);
});
