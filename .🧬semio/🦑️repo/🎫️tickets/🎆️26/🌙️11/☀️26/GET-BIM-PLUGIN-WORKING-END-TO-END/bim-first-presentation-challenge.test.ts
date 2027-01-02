import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { BrowserPaintReceipts } from "./bim-browser-paint-receipts";
import { BrowserFirstPaint, type MountPaintChallengeV1 } from "./bim-first-presentation-challenge";
import vectors from "./bim-first-presentation-challenge.vectors.json";

const offer: MountPaintChallengeV1 = {
  kind:"browser-actor-mount-paint-challenge",
  scope:{spaceId:"site",documentId:"bim"},clientInstanceId:"client",
  verifiedSurfaceId:"surface",activationGeneration:"4",instanceId:0,
  receipt:[1,3],surface:"plan",revision:7,challenge:"1",
  mount:{session:"actor",type:"mount",sequence:3,windowId:"plan",kind:"plan",incarnation:"new"},
};
const confirmation = {...offer,kind:"browser-actor-mount-paint-challenge-confirmed" as const};

test("the browser never sends or accepts a new receipt before the exact presentation commits", () => {
  const bank = new BrowserPaintReceipts(), pending = new BrowserFirstPaint(bank);
  const old = {...offer,mount:{...offer.mount,sequence:1,incarnation:"old"},kind:"browser-actor-mount-paint" as const};
  expect(pending.offer(offer)).toBe(false);
  bank.appliedPatch(old);
  expect(bank.confirm(old)).toBe(true);
  expect(pending.offer(offer)).toBe(true);
  expect(pending.confirm(confirmation)).toBe(false);
  expect(bank.get(offer,offer.mount,7)).toBeNull();
  const sent: unknown[] = [];
  let live = false;
  const present = pending.capture(offer,offer.mount,7,() => live,ack => { sent.push(ack); return true; })!;
  expect(present()).toBe(false);
  live = true;
  expect(present()).toBe(true);
  expect(present()).toBe(false);
  expect(sent).toEqual([{...offer,kind:"browser-actor-mount-paint-challenge-ack"}]);
  expect(pending.confirm(confirmation)).toBe(true);
  expect(bank.get(offer,offer.mount,7)?.mount).toEqual(offer.mount);
  expect(bank.get(old,old.mount,7)).toBeNull();
});

test("the exact presented challenge and confirmation tuple agrees with SQLite", () => {
  using db = new Database(":memory:");
  const compare = db.query("SELECT ?1 = ?2 AS accepted");
  for (const [field,expected] of vectors) {
    const bank = new BrowserPaintReceipts(), pending = new BrowserFirstPaint(bank);
    bank.appliedPatch(offer);
    expect(pending.offer(offer)).toBe(true);
    expect(pending.capture(offer,offer.mount,7,() => true,() => true)!()).toBe(true);
    const answer = {...confirmation,scope:{...confirmation.scope},mount:{...confirmation.mount}};
    if (field === "challenge" || field === "clientInstanceId" || field === "activationGeneration") answer[field] += "-other";
    if (field === "revision") answer.revision++;
    if (field === "receipt") answer.receipt = [2];
    if (field === "documentId") answer.scope.documentId += "-other";
    if (field === "windowId" || field === "incarnation") answer.mount[field] += "-other";
    expect(Boolean((compare.get(JSON.stringify(confirmation),JSON.stringify(answer)) as {accepted:number}).accepted)).toBe(expected);
    expect(pending.confirm(answer)).toBe(expected);
    if (!expected) expect(pending.confirm(confirmation)).toBe(true);
  }
});

test("replaced presentations and patch revisions invalidate pending challenge callbacks", () => {
  const bank = new BrowserPaintReceipts(), pending = new BrowserFirstPaint(bank);
  bank.appliedPatch(offer);
  expect(pending.offer(offer)).toBe(true);
  expect(pending.capture(offer,{...offer.mount,incarnation:"old"},7,() => true,() => true)).toBeUndefined();
  const old = pending.capture(offer,offer.mount,7,() => true,() => true)!;
  bank.appliedPatch({...offer,revision:8,receipt:[4]});
  expect(old()).toBe(false);
  expect(pending.confirm(confirmation)).toBe(false);
});
