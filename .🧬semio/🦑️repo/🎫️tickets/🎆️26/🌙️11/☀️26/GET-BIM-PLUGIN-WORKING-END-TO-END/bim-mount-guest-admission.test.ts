import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import vectors from "./bim-mount-guest-admission.vectors.json";
import type { MountTransition } from "./bim-mount-receiver.ts";

const directory = new URL("./🗑️generated/bim-mount-guest-admission-stage/", import.meta.url);
const parent = new URL("./🗑️generated/schedule-outline-disabled-pane-anchors-reviewed/", import.meta.url);
const get = (dir: URL, name: string) => readFileSync(new URL(name, dir));
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
type Row = { path: string; before: string; after: string };
const receipt = JSON.parse(get(directory, "review.json").toString()) as { parent: string; changes: Row[] };
const sealed = JSON.parse(get(parent, "review.json").toString()) as { changes: Row[] };
const checkpoint = JSON.parse(get(parent, "../bim-candidate-source-1625.json").toString());
function source(suffix: string) {
  const row = receipt.changes.find(row => row.path.endsWith(suffix))!;
  expect(sealed.changes.find(item => item.path === row.path)?.after).toBe(row.before);
  const bytes = get(directory, row.after);
  expect(sha(bytes)).toBe(row.after);
  return bytes.toString();
}
function moduleURL(source: string) {
  return "data:text/javascript;base64," + Buffer.from(new Bun.Transpiler({ loader: "ts" }).transformSync(source)).toString("base64");
}
const patchURL = pathToFileURL(checkpoint.root + "/🧰️framework/🔨️modules/🌐️browser-bundle/🩹️patch-handoff/🟦️.ts").href;
const codecURL = moduleURL(source("/🧱️worker-wire/🪟️mount/🟦️.ts").replace("../../../🌐️browser-bundle/🩹️patch-handoff/🟦️.ts", patchURL));
const { MountReceiver } = await import(codecURL);
const { ActionReservations } = await import(moduleURL(source("/🗃️state/mount-action-reservations.ts").replace(/from "[^"]+";/u, "from " + JSON.stringify(codecURL) + ";")));
const open = { session: "actor", type: "mount", sequence: 1, windowId: "plan", kind: "plan", incarnation: "old" } as const;
const close = { ...open, type: "close", sequence: 2 } as const;
const next = { ...open, sequence: 3, incarnation: "new" } as const;

test("the exact open is single-flight, blocks paint and survives a rejected attempt", async () => {
  expect(sha(get(directory, "review.json"))).toBe("6917864b92e787e4b4914fe04d5a6bef2e628a01a323d861f49700a219469a4c");
  expect(sha(get(parent, "review.json"))).toBe(receipt.parent);
  const first = Promise.withResolvers<void>();
  let attempts = 0;
  const receiver = new MountReceiver("actor", async () => {}, 8, async () => { if (++attempts === 1) await first.promise; });
  const a = receiver.receive(open), b = receiver.receive({ ...open });
  await expect(receiver.receive({ ...open, incarnation: "foreign" })).rejects.toThrow("pending");
  await expect(receiver.receive(close)).rejects.toThrow("pending");
  expect(attempts).toBe(1);
  expect(receiver.current(open.windowId)).toBeNull();
  expect(receiver.paint(open, 7)).toBe(false);
  const failed = Promise.allSettled([a, b]);
  first.reject(Error("guest refused"));
  expect((await failed).map(result => result.status)).toEqual(["rejected", "rejected"]);
  expect(receiver.current(open.windowId)).toBeNull();
  await expect(receiver.receive({ ...open, incarnation: "foreign" })).rejects.toThrow("pending");
  await expect(receiver.receive(open)).resolves.toEqual(open);
  await expect(receiver.receive(open)).resolves.toEqual(open);
  expect(attempts).toBe(2);
  expect(receiver.admits(open, 7)).toBe(false);
  expect(receiver.paint(open, 7)).toBe(true);
  expect(receiver.admits(open, 7)).toBe(true);
});

test("close clears paint immediately, waits on existing action and guest, and keeps another window independent", async () => {
  const request = Promise.withResolvers<void>(), retired = Promise.withResolvers<void>(), activation = Promise.withResolvers<void>();
  const retirementStarted = Promise.withResolvers<void>();
  const owner = {}, actionOwner = {}, events: string[] = [];
  const reservations = new ActionReservations("actor", owner, async () => {
    events.push("retire");
    retirementStarted.resolve();
    await retired.promise;
  }, async () => { await request.promise; }, async (mount: MountTransition) => {
    events.push(mount.windowId + "/" + mount.sequence);
    if (mount.sequence === 3) await activation.promise;
  });
  const receiver = reservations.receiver;
  await receiver.receive(open);
  expect(receiver.paint(open, 7)).toBe(true);
  const hold = reservations.reserve(owner, actionOwner, { mount: open, revision: 7 });
  const operation = hold.started(actionOwner, { sequence: 1 });
  const closing = receiver.receive(close);
  expect(receiver.current(open.windowId)).toBeNull();
  expect(reservations.reserve(owner, {}, { mount: open, revision: 7 })).toBeNull();
  await expect(receiver.receive(next)).rejects.toThrow("pending");
  const section = { ...open, windowId: "section", kind: "section" };
  await receiver.receive(section);
  expect(events).toEqual(["plan/1", "section/1"]);
  request.resolve();
  await operation;
  await retirementStarted.promise;
  expect(events.at(-1)).toBe("retire");
  await expect(receiver.receive(next)).rejects.toThrow("pending");
  retired.resolve();
  await closing;
  const reopening = receiver.receive(next);
  expect(receiver.paint(next, 7)).toBe(false);
  reservations.close();
  activation.resolve();
  await expect(reopening).rejects.toThrow("owner retired");
  expect(receiver.current(next.windowId)).toBeNull();
});

test("the activation and paint admission vectors agree with SQLite", async () => {
  const db = new Database(":memory:");
  try {
    const compare = db.query("SELECT CASE WHEN ?1 = 1 AND ?2 = 1 AND ?3 = 1 THEN 1 ELSE 0 END AS allowed");
    for (const row of vectors) {
      const guest = Promise.withResolvers<void>();
      const receiver = new MountReceiver(open.session, async () => {}, 8, async () => guest.promise);
      const event = row.committed ? open : { ...open, incarnation: "different" };
      const pending = receiver.receive(event);
      if (row.activation) { guest.resolve(); await pending; }
      if (row.painted) receiver.paint(event, 7);
      expect(Number(receiver.admits(open, 7))).toBe(row.allowed);
      expect(compare.get(row.committed, row.activation, row.painted)).toEqual({ allowed: row.allowed });
      guest.resolve();
      await pending;
    }
  } finally { db.close(); }
});

test("a store patch cannot establish first presentation after open or same-ID reopen", async () => {
  const stage = new URL("./🗑️generated/bim-mount-first-presentation-only-stage/", import.meta.url);
  const bytes = get(stage, "review.json");
  expect(sha(bytes)).toBe("02c8e97d2e1615170c83ba8aaa42abb6a4c6f962530ca9f5f4ba9d428d5a77e2");
  const layer = JSON.parse(bytes.toString()) as { changes: Row[] };
  const entry = layer.changes.find(row => row.path.endsWith("/🧱️worker-wire/🪟️mount/🟦️.ts"))!;
  const wire = get(stage, entry.after);
  expect(sha(wire)).toBe(entry.after);
  const { MountReceiver: Receiver, MountPaintChallenges } = await import(moduleURL(wire.toString().replace("../../../🌐️browser-bundle/🩹️patch-handoff/🟦️.ts", patchURL)));
  const recipient = new Receiver(open.session, async () => {}, 8, async () => {});
  const challenge = new MountPaintChallenges(recipient, () => true);
  const patch = {
    scope: { spaceId: "site", documentId: "bim" }, clientInstanceId: "client",
    verifiedSurfaceId: "surface", activationGeneration: "4", instanceId: 0,
    surface: "plan", revision: 7, receipt: [1, 0, 1, 1],
  };
  await recipient.receive(open);
  expect(recipient.paintPatch(open, 7)).toBe(false);
  expect(recipient.admits(open, 7)).toBe(false);
  const offer = challenge.issue({ ...patch, mount: open });
  expect(offer).toBeTruthy();
  expect(challenge.acknowledge({ ...offer, kind: "browser-actor-mount-paint-challenge-ack" })).toBeTruthy();
  expect(recipient.paintPatch(open, 8)).toBe(true);
  await recipient.receive(close);
  await recipient.receive(next);
  expect(recipient.paintPatch(open, 9)).toBe(false);
  expect(recipient.paintPatch(next, 9)).toBe(false);
  expect(recipient.admits(next, 9)).toBe(false);
  const integration = layer.changes.find(row => row.path.endsWith("/🩹️ui-patch-reconciliation/🟦️.ts"))!;
  const worker = get(stage, integration.after);
  expect(sha(worker)).toBe(integration.after);
  expect(worker.toString()).toContain("renderMounts.paintPatch(mount, revision)");
});
