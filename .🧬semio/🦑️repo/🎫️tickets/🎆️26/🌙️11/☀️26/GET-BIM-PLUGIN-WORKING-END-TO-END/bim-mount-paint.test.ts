import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { MountReceiver } from "./bim-mount-receiver";
import { bindMountPaint } from "./bim-mount-paint";

test("the browser acknowledgement paints only the mount captured at publication", async () => {
  const receiver = new MountReceiver("session", async () => {});
  const first = { session:"session", sequence:1, type:"mount" as const, windowId:"outline", kind:"outline", incarnation:"first" };
  const offer = { scope:{spaceId:"s",documentId:"d"}, verifiedSurfaceId:"v", activationGeneration:"1", instanceId:1, receipt:[1,2], patches:[{surface:"outline",revision:7}] };
  const result = { ...offer, verdicts:[{surface:"outline",revision:7,outcome:"acknowledged" as const}] };
  await receiver.receive(first);
  const old = bindMountPaint(receiver, offer);
  await receiver.receive({...first, sequence:2, type:"close"});
  const reopened = {...first, sequence:3, incarnation:"second"};
  await receiver.receive(reopened);
  old(result);
  expect(receiver.admits(reopened, 7)).toBe(false);
  const fresh = bindMountPaint(receiver, offer);
  fresh({...result,receipt:[1,3]});
  expect(receiver.admits(reopened, 7)).toBe(false);
  fresh({...result,verdicts:[{...result.verdicts[0],revision:8}]});
  expect(receiver.admits(reopened, 7)).toBe(false);
  fresh(result);
  expect(receiver.admits(reopened, 7)).toBe(true);
});

test("rejection, missing receiver and replay do not mint paint authority", async () => {
  const receiver = new MountReceiver("s", async () => {});
  const mount = {session:"s",sequence:1,type:"mount" as const,windowId:"w",kind:"k",incarnation:"i"};
  await receiver.receive(mount);
  const offer = {scope:{spaceId:"s",documentId:"d"},verifiedSurfaceId:"v",activationGeneration:"1",instanceId:1,receipt:[9],patches:[{surface:"w",revision:1}]};
  const result = {...offer,verdicts:[{surface:"w",revision:1,outcome:"rejected" as const}]};
  const rejected = bindMountPaint(receiver,offer);
  rejected(result);
  rejected({...result,verdicts:[{...result.verdicts[0],outcome:"acknowledged"}]});
  expect(receiver.admits(mount,1)).toBe(false);
  bindMountPaint(null,offer)({...result,verdicts:[{...result.verdicts[0],outcome:"acknowledged"}]});
  expect(receiver.admits(mount,1)).toBe(false);
});

test("the staged publication captures before sending and paints after exact result", () => {
  const dir = new URL("./🗑️generated/bim-mount-paint-stage/", import.meta.url);
  const review = JSON.parse(readFileSync(new URL("review.json", dir), "utf8"));
  const route = readFileSync(new URL(review.changes[0].after, dir), "utf8");
  const helper = readFileSync(new URL(review.changes[1].after, dir));
  expect(Bun.SHA256.hash(helper, "hex")).toBe(review.changes[1].after);
  expect(route.indexOf("bindMountPaint(this.session.mountPaintReceiver(), offer)")).toBeLessThan(route.indexOf("await this.awaitUiPatchResult(offer)"));
  expect(route.indexOf("acknowledgeMountPaint(result)")).toBeGreaterThan(route.indexOf("await this.awaitUiPatchResult(offer)"));
});

test("SQLite independently confirms an old incarnation cannot update the reopened row", () => {
  const db = new Database(":memory:");
  db.run("CREATE TABLE mounts (window TEXT PRIMARY KEY, incarnation TEXT, painted INTEGER)");
  db.run("INSERT INTO mounts VALUES (?, ?, NULL)", ["outline", "first"]);
  db.run("UPDATE mounts SET incarnation = ?, painted = NULL WHERE window = ?", ["second", "outline"]);
  db.run("UPDATE mounts SET painted = ? WHERE window = ? AND incarnation = ?", [7, "outline", "first"]);
  expect(db.query("SELECT painted FROM mounts").get()).toEqual({painted:null});
  db.run("UPDATE mounts SET painted = ? WHERE window = ? AND incarnation = ?", [7, "outline", "second"]);
  expect(db.query("SELECT painted FROM mounts").get()).toEqual({painted:7});
  db.close();
});
