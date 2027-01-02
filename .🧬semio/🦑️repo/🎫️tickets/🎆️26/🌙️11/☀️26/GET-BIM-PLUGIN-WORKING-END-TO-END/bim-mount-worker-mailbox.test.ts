import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { MountIngress } from "./bim-mount-ingress";
import { MountReceiver } from "./bim-mount-receiver";
import { MountWorkerMailbox, type MountWorkerRequest } from "./bim-mount-worker-mailbox";
import vectors from "./bim-mount-worker-mailbox.vectors.json";

const request: MountWorkerRequest = {
  kind: "browser-actor-mount-transition",
  scope: { spaceId: "space", documentId: "document" },
  clientInstanceId: "client",
  activationGeneration: "42",
  transition: { session: "session", sequence: 14, type: "close", windowId: "outline", kind: "plan", incarnation: "previous" },
};
const acknowledgment = { ...request, kind: "browser-actor-mount-transition-ack" as const };

test("the mailbox accepts only the entire owner and transition tuple", async () => {
  const db = new Database(":memory:");
  const compare = db.query("SELECT worker = 1 AND expected = response AS accepts FROM (SELECT ? AS worker, ? AS expected, ? AS response)");
  try {
    for (const [field, expected] of vectors) {
      const owner = {};
      const message = { ...acknowledgment, scope: { ...acknowledgment.scope }, transition: { ...acknowledgment.transition } };
      const endpoint = field === "worker" ? {} : owner;
      if (field === "spaceId" || field === "documentId") message.scope[field] += "-other";
      else if (field === "clientInstanceId") message.clientInstanceId += "-other";
      else if (field === "activationGeneration") message.activationGeneration = "43";
      else if (field === "sequence") message.transition.sequence++;
      else if (field === "type") message.transition.type = "mount";
      else if (field === "session" || field === "windowId" || field === "kind" || field === "incarnation") message.transition[field] += "-other";
      const oracle = compare.get(Number(endpoint === owner), JSON.stringify(acknowledgment), JSON.stringify(message)) as { accepts: number };
      expect(Boolean(oracle.accepts)).toBe(expected);
      const mailbox = new MountWorkerMailbox();
      const pending = mailbox.send(owner, request, () => {}, () => true, new AbortController().signal);
      expect(mailbox.acknowledge(endpoint, message)).toBe(expected);
      if (!expected) expect(mailbox.acknowledge(owner, acknowledgment)).toBe(true);
      expect(await pending).toEqual(request.transition);
      expect(mailbox.acknowledge(owner, acknowledgment)).toBe(false);
    }
  } finally { db.close(); }
});

test("a replacement activation cannot settle an old request", async () => {
  const mailbox = new MountWorkerMailbox();
  const worker = {};
  let owns = true;
  const pending = mailbox.send(worker, request, () => {}, () => owns, new AbortController().signal);
  owns = false;
  expect(mailbox.acknowledge(worker, acknowledgment)).toBe(false);
  await expect(pending).rejects.toThrow("no longer owns");
  await expect(mailbox.send(worker, request, () => { throw Error("stale send reached Worker"); },
    () => owns, new AbortController().signal)).rejects.toThrow("no longer owns");
});

test("abort retires just that delivery and allows an exact retry", async () => {
  const mailbox = new MountWorkerMailbox();
  const worker = {};
  const controller = new AbortController();
  const pending = mailbox.send(worker, request, () => {}, () => true, controller.signal);
  await expect(mailbox.send(worker, request, () => {}, () => true, controller.signal)).rejects.toThrow("already pending");
  controller.abort(new Error("delivery interrupted"));
  await expect(pending).rejects.toThrow("delivery interrupted");
  expect(mailbox.acknowledge(worker, acknowledgment)).toBe(false);
  const next = mailbox.send(worker, request, () => {}, () => true, new AbortController().signal);
  expect(mailbox.acknowledge(worker, acknowledgment)).toBe(true);
  expect(await next).toEqual(request.transition);
});

test("a synchronous acknowledgment and a thrown send release their delivery slots", async () => {
  const mailbox = new MountWorkerMailbox();
  const worker = {};
  const signal = new AbortController().signal;
  await expect(mailbox.send(worker, request, () => { throw Error("post failed"); }, () => true, signal)).rejects.toThrow("post failed");
  const result = await mailbox.send(worker, request, () => {
    expect(mailbox.acknowledge(worker, acknowledgment)).toBe(true);
  }, () => true, signal);
  expect(result).toEqual(request.transition);
});

test("a Worker fault rejects its deliveries without affecting a replacement", async () => {
  const mailbox = new MountWorkerMailbox();
  const previous = {};
  const current = {};
  const signal = new AbortController().signal;
  const old = mailbox.send(previous, request, () => {}, () => true, signal);
  const next = mailbox.send(current, request, () => {}, () => true, signal);
  mailbox.close(previous, Error("worker fault"));
  await expect(old).rejects.toThrow("worker fault");
  expect(mailbox.acknowledge(previous, acknowledgment)).toBe(false);
  expect(mailbox.acknowledge(current, acknowledgment)).toBe(true);
  expect(await next).toEqual(request.transition);
});

test("the browser cannot reuse an Outline pane until its exact Worker close settles", async () => {
  const mailbox = new MountWorkerMailbox();
  const worker = {};
  const posted: MountWorkerRequest[] = [];
  let incarnation = 0;
  const signal = new AbortController().signal;
  const ingress = new MountIngress("session", () => String(++incarnation), transition =>
    mailbox.send(worker, { ...request, transition }, message => posted.push(message), () => true, signal));
  const settlement = Promise.withResolvers<void>();
  const receiver = new MountReceiver("session", () => settlement.promise);
  const handle = async (message: MountWorkerRequest) => ({
    ...message, kind: "browser-actor-mount-transition-ack" as const, transition: await receiver.receive(message.transition),
  });
  const first = ingress.mount("outline", "plan");
  const firstAck = await handle(posted.shift()!);
  expect(mailbox.acknowledge(worker, firstAck)).toBe(true);
  const original = await first;
  expect(receiver.paint(original, 1)).toBe(true);
  const closing = ingress.close("outline", async () => true);
  await Promise.resolve();
  const closeAck = handle(posted.shift()!);
  expect(receiver.admits(original, 1)).toBe(false);
  expect(mailbox.acknowledge(worker, firstAck)).toBe(false);
  await expect(ingress.mount("outline", "plan")).rejects.toThrow("transition unavailable");
  settlement.resolve();
  expect(mailbox.acknowledge(worker, await closeAck)).toBe(true);
  expect(await closing).toBe(true);
  const reopening = ingress.mount("outline", "plan");
  expect(mailbox.acknowledge(worker, await handle(posted.shift()!))).toBe(true);
  const current = await reopening;
  expect(current.incarnation).not.toBe(original.incarnation);
  expect(receiver.paint(original, 1)).toBe(false);
  expect(receiver.paint(current, 1)).toBe(true);
});

test("the staged Shell adapter binds its mailbox to the frozen Worker and source", () => {
  const directory = new URL("./🗑️generated/bim-mount-worker-bound-mailbox-stage/", import.meta.url);
  const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
  const bytes = readFileSync(new URL("review.json", directory));
  expect(sha(bytes)).toBe("6e5fe8cd9fd883726fc83834981012a98eaa90287f998d099680292aca66f8f0");
  const review = JSON.parse(bytes.toString());
  const base = readFileSync(new URL("../bim-candidate-source-1625.json", directory));
  expect(sha(base)).toBe(review.native);
  const worker = readFileSync(new URL("../bim-mount-worker-frozen-stage/review.json", directory));
  expect(sha(worker)).toBe(review.worker);
  const { root } = JSON.parse(base.toString());
  for (const change of review.changes) {
    const staged = readFileSync(new URL(change.after, directory));
    expect(sha(staged)).toBe(change.after);
    if (change.before === null) {
      expect(() => readFileSync(join(root, change.path))).toThrow(expect.objectContaining({ code: "ENOENT" }));
      expect(staged.toString()).toContain("class MountWorkerMailbox");
    } else {
      expect(sha(readFileSync(join(root, change.path)))).toBe(change.before);
      expect(staged.toString()).toContain('const bindBrowserActorMount = useCallback((runtimeKey: string) =>');
      expect(staged.toString()).toContain('return (transition: MountWorkerRequest["transition"], signal: AbortSignal) =>');
      expect(staged.toString()).toContain('request => worker.postMessage({ wire: encodeBackboneWorkerRequest(request) })');
      expect(staged.toString()).toContain('backboneWorkerRef.current === worker) mountMailbox.acknowledge(worker, message)');
    }
  }
});
