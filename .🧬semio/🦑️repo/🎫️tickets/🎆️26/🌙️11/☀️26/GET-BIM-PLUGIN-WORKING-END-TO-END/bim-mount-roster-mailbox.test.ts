import { expect, test } from "bun:test";
import { MountWorkerMailbox } from "./bim-mount-roster-mailbox";
import vectors from "./bim-mount-worker-mailbox.vectors.json" with { type: "json" };
const request = () => ({ kind: "browser-actor-mount-transition" as const, scope: { spaceId: "s", documentId: "d" }, clientInstanceId: "c", activationGeneration: "2", transition: { session: "session", sequence: 1, type: "mount" as const, windowId: "w", kind: "k", incarnation: "i" } });
const rejection = (r: ReturnType<typeof request>, outcome: "owner-invalid" | "roster-not-ready") => ({ ...r, kind: "browser-actor-mount-transition-rejected" as const, outcome });
const wait = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));
test("rejection requires the exact worker and all activation and transition fields", async () => {
  const box = new MountWorkerMailbox(), worker = {}, req = request(), controller = new AbortController();
  const run = box.send(worker, req, () => {}, () => true, controller.signal);
  for (const [field] of vectors.slice(1)) {
    const message = structuredClone(rejection(req, "owner-invalid"));
    let source: any = message;
    if (field === "spaceId" || field === "documentId") source = message.scope;
    else if (field !== "worker" && field !== "clientInstanceId" && field !== "activationGeneration") source = message.transition;
    if (field !== "worker") source[field] = field === "sequence" ? 2 : field === "type" ? "close" : "other";
    expect(box.rejected(field === "worker" ? {} : worker, message)).toBe(false);
  }
  expect(box.rejected(worker, rejection(req, "owner-invalid"))).toBe(true);
  await expect(run).rejects.toThrow("owner-invalid");
});
test("only roster rejection retries, with an exact request and bounded attempts", async () => {
  const box = new MountWorkerMailbox(), worker = {}, req = request(), sent: any[] = [];
  const run = box.send(worker, req, item => sent.push(structuredClone(item)), () => true, new AbortController().signal);
  for (let n = 0; n < 3; n++) {
    expect(box.rejected(worker, rejection(req, "roster-not-ready"))).toBe(true);
    await wait(140);
    expect(sent.length).toBe(n + 2);
    expect(sent[n + 1]).toEqual(sent[0]);
  }
  expect(box.rejected(worker, rejection(req, "roster-not-ready"))).toBe(true);
  await expect(run).rejects.toThrow("roster-not-ready");
  expect(sent).toHaveLength(4);
});
test("abort, retired owner and lost acknowledgement do not cause retry", async () => {
  const box = new MountWorkerMailbox(), worker = {}, req = request(), controller = new AbortController();
  let count = 0, current = true;
  const run = box.send(worker, req, () => count++, () => current, controller.signal);
  expect(box.rejected(worker, rejection(req, "roster-not-ready"))).toBe(true);
  controller.abort(Error("cancelled"));
  await expect(run).rejects.toThrow("cancelled");
  await wait(140); expect(count).toBe(1);
  const retired = box.send(worker, req, () => count++, () => current, new AbortController().signal);
  current = false;
  expect(box.rejected(worker, rejection(req, "roster-not-ready"))).toBe(false);
  await expect(retired).rejects.toThrow("no longer owns");
  current = true;
  const lost = new AbortController();
  const pending = box.send(worker, req, () => count++, () => current, lost.signal);
  await wait(140); expect(count).toBe(3);
  lost.abort(Error("unconfirmed")); await expect(pending).rejects.toThrow("unconfirmed");
});
test("exact acknowledgement during retry wait settles once", async () => {
  const box = new MountWorkerMailbox(), worker = {}, req = request(); let count = 0;
  const run = box.send(worker, req, () => count++, () => true, new AbortController().signal);
  expect(box.rejected(worker, rejection(req, "roster-not-ready"))).toBe(true);
  expect(box.acknowledge(worker, { ...req, kind: "browser-actor-mount-transition-ack" })).toBe(true);
  expect(await run).toEqual(req.transition); await wait(140); expect(count).toBe(1);
});

test("terminal owner rejection interrupts a scheduled retry", async () => {
  const box = new MountWorkerMailbox(), worker = {}, req = request(); let count = 0;
  const run = box.send(worker, req, () => count++, () => true, new AbortController().signal);
  expect(box.rejected(worker, rejection(req, "roster-not-ready"))).toBe(true);
  expect(box.rejected(worker, rejection(req, "roster-not-ready"))).toBe(false);
  expect(box.rejected(worker, rejection(req, "owner-invalid"))).toBe(true);
  await expect(run).rejects.toThrow("owner-invalid");
  await wait(140); expect(count).toBe(1);
});

test("lost acknowledgement permits a later explicit retry of the original request", async () => {
  const box = new MountWorkerMailbox(), worker = {}, req = request(), sent: any[] = [], controller = new AbortController();
  const first = box.send(worker, req, item => sent.push(structuredClone(item)), () => true, controller.signal);
  controller.abort(Error("unconfirmed")); await expect(first).rejects.toThrow("unconfirmed");
  const second = box.send(worker, req, item => sent.push(structuredClone(item)), () => true, new AbortController().signal);
  expect(sent[1]).toEqual(sent[0]);
  expect(box.acknowledge(worker, { ...req, kind: "browser-actor-mount-transition-ack" })).toBe(true);
  expect(await second).toEqual(req.transition);
});

test("worker close cancels a scheduled retry", async () => {
  const box = new MountWorkerMailbox(), worker = {}, req = request(); let count = 0;
  const run = box.send(worker, req, () => count++, () => true, new AbortController().signal);
  expect(box.rejected(worker, rejection(req, "roster-not-ready"))).toBe(true);
  box.close(worker, Error("worker closed")); await expect(run).rejects.toThrow("worker closed");
  await wait(140); expect(count).toBe(1);
});
