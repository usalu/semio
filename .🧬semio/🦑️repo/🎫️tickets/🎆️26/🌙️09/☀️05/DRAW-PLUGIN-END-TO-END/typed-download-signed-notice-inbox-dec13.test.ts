import { expect, test } from "bun:test";
import { SignedDownloadNoticeInbox } from "./notice.ts";

const notice = (activationGeneration: string, operation: string) => ({
  kind: "browser-actor-typed-download", scope: { spaceId: "space", documentId: "doc" },
  clientInstanceId: "client", verifiedSurfaceId: "surface", activationGeneration, instanceId: 0,
  notice: { downloadTypedOperation: { origin: { receiver: 0, operation, generation: "5", sequence: 0, attempt: 0 } } },
});

test("deduplicates pre-mount offers and reoffers until the exact generation can deliver", () => {
  const inbox = new SignedDownloadNoticeInbox();
  const earlier = notice("4", "18446744073709551615");
  const later = notice("6", "18446744073709551615");
  inbox.offer("document", earlier);
  inbox.offer("document", earlier);
  inbox.offer("document", later);
  const seen: string[] = [];
  const detach = inbox.bind(({ message }) => {
    seen.push(message.activationGeneration);
    return message.activationGeneration === "4";
  });
  expect(seen).toEqual(["4", "6"]);
  inbox.bind(({ message }) => { seen.push(message.activationGeneration); return true; });
  detach();
  expect(seen).toEqual(["4", "6", "6"]);
});

test("rejects a non-download effect and never invokes the Shell presenter", () => {
  const inbox = new SignedDownloadNoticeInbox();
  const seen: unknown[] = [];
  inbox.bind(message => { seen.push(message); return true; });
  expect(() => inbox.offer("document", { ...notice("4", "7"), notice: { notify: { message: "x" } } })).toThrow("signed-download-notice.invalid");
  expect(seen).toHaveLength(0);
});
