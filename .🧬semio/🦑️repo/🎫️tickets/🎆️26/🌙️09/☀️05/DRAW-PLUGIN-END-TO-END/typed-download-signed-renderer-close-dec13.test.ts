import { expect, test } from "bun:test";
import { SignedDownloadNoticeInbox } from "./inbox.ts";
import { typedDownloadRetirementOwner as retirement } from "./scheduler.ts";

const captured = { clientInstanceId: "client", verifiedSurfaceId: "surface", activationGeneration: "4", instanceId: 0 };
const replacement = { ...captured, activationGeneration: "5" };
const origin = { receiver: 0, operation: 44n, generation: 1n, sequence: 3, attempt: 0 };
const close = (owner: typeof captured) => ({ kind: "browser-actor-typed-download-closed", ...owner });

test("verified close releases all ports of the original lifetime after its mailbox is replaced", async () => {
  const inbox = new SignedDownloadNoticeInbox();
  const oldMailbox = {};
  const oldOwner = inbox.captureNativeOwner("doc-one", captured, oldMailbox);
  const nextOwner = inbox.captureNativeOwner("doc-one", replacement, {});
  const otherOwner = inbox.captureNativeOwner("doc-two", captured, {});
  expect(inbox.captureNativeOwner("doc-one", captured, oldMailbox)).toBe(oldOwner);
  let retired = 0;
  let driven = 0;
  function bind(owner: object) {
    const port = {
      async read() { return { tag: "pending" }; },
      async retire() { retired++; return "accepted"; },
      async drive() { driven++; },
    };
    retirement.bindNativeCloseOwner(port, owner);
    retirement.retain(origin, port);
    return port;
  }
  bind(oldOwner);
  const oldPort = bind(oldOwner);
  bind(nextOwner);
  bind(otherOwner);
  expect(retirement.size).toBe(4);
  inbox.confirmNativeClose("doc-one", close(captured));
  expect([oldOwner.closed, nextOwner.closed, otherOwner.closed]).toEqual([true, false, false]);
  await retirement.retry();
  expect([retired, driven, retirement.size]).toEqual([2, 2, 0]);
  retirement.retain(origin, oldPort);
  expect(retirement.size).toBe(0);
});

test("close before mounting discards only the matching staged notice", () => {
  const inbox = new SignedDownloadNoticeInbox();
  const notice = (owner: typeof captured) => ({
    ...owner, kind: "browser-actor-typed-download",
    notice: { downloadTypedOperation: { origin: { ...origin, operation: "44", generation: "1" } } },
  });
  inbox.offer("doc-one", notice(captured));
  inbox.offer("doc-one", notice(replacement));
  inbox.confirmNativeClose("doc-one", close(captured));
  inbox.offer("doc-one", notice(captured));
  const delivered: string[] = [];
  inbox.bind(({ message }) => { delivered.push(message.activationGeneration); return true; });
  expect(delivered).toEqual(["5"]);
  expect(inbox.captureNativeOwner("doc-one", captured, {}).closed).toBe(true);
});
