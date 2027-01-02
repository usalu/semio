import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { BrowserPaintReceipts } from "./bim-browser-paint-receipts";
const owner = {scope:{spaceId:"s",documentId:"d"},clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"1",instanceId:0};
const mount = {session:"session",sequence:1,type:"mount" as const,windowId:"w",kind:"outline",incarnation:"first"};
const patch = {...owner,surface:"w",revision:7,receipt:[1,2]};
const receipt = {...patch,kind:"browser-actor-mount-paint" as const,mount};
test("only the exact applied and worker confirmed paint is queryable", () => {
  const paints = new BrowserPaintReceipts();
  expect(paints.confirm(receipt)).toBe(false);
  paints.appliedPatch(patch);
  expect(paints.confirm({...receipt,receipt:[1,3]})).toBe(false);
  expect(paints.confirm({...receipt,activationGeneration:"2"})).toBe(false);
  expect(paints.confirm({...receipt,surface:"other"})).toBe(false);
  expect(paints.confirm(receipt)).toBe(true);
  expect(paints.get(owner,mount,7)).toEqual(receipt);
  expect(paints.get(owner,{...mount,incarnation:"second",sequence:3},7)).toBeNull();
  paints.appliedPatch({...patch,receipt:[2,3],revision:8});
  expect(paints.confirm(receipt)).toBe(false);
  expect(paints.get(owner,mount,7)).toBeNull();
  expect(paints.confirm({...receipt,receipt:[2,3],revision:8})).toBe(true);
  paints.clear();
  expect(paints.get(owner,mount,8)).toBeNull();
});
test("SQLite independently requires full patch and incarnation identity", () => {
  const db = new Database(":memory:");
  db.run("CREATE TABLE paint (incarnation TEXT, revision INTEGER, receipt TEXT)");
  db.run("INSERT INTO paint VALUES (?, ?, ?)",["second",8,"2,3"]);
  expect(db.query("SELECT count(*) AS n FROM paint WHERE incarnation=? AND revision=? AND receipt=?").get("first",7,"1,2")).toEqual({n:0});
  expect(db.query("SELECT count(*) AS n FROM paint WHERE incarnation=? AND revision=? AND receipt=?").get("second",8,"2,3")).toEqual({n:1});
  db.close();
});

test("duplicate or older patch deliveries preserve the original paint exactly once", () => {
  const paints = new BrowserPaintReceipts();
  paints.appliedPatch(patch);
  expect(paints.confirm(receipt)).toBe(true);
  paints.appliedPatch({...patch,receipt:[1,2]});
  paints.appliedPatch({...patch,receipt:[0],revision:6});
  expect(paints.confirm(receipt)).toBe(false);
  expect(paints.confirm({...receipt,mount:{...mount,incarnation:"replacement",sequence:3}})).toBe(false);
  expect(paints.get(owner,mount,7)).toEqual(receipt);
});
