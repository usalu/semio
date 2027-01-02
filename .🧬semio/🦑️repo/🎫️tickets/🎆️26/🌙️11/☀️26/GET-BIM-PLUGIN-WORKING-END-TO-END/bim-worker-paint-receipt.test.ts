import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { MountReceiver } from "./bim-mount-receiver";
const dir = new URL("./🗑️generated/bim-worker-paint-receipt-stage/", import.meta.url);
const reviewBytes = readFileSync(new URL("review.json",dir));
const review = JSON.parse(reviewBytes.toString());
const object = (suffix:string) => {
  const row = review.changes.find((row:{path:string}) => row.path.endsWith(suffix));
  const source = readFileSync(new URL(row.after,dir),"utf8");
  expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);
  return source;
};
const load = async (source:string) => import("data:text/javascript;base64," + Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(source)).toString("base64"));

test("only an exact acknowledgement of the still current mount emits its original receipt", async () => {
  const { bindMountPaint } = await load(object("🩹️ui-patch-reconciliation/mount-paint.ts"));
  const receiver = new MountReceiver("session",async () => {});
  const mount = {session:"session",sequence:1,type:"mount" as const,windowId:"w",kind:"outline",incarnation:"first"};
  const offer = {scope:{spaceId:"s",documentId:"d"},verifiedSurfaceId:"v",activationGeneration:"1",instanceId:0,receipt:[1,2],patches:[{surface:"w",revision:7}]};
  const result = {...offer,verdicts:[{surface:"w",revision:7,outcome:"acknowledged" as const}]};
  await receiver.receive(mount);
  const old = bindMountPaint(receiver,offer);
  expect(old({...result,receipt:[1,3]})).toEqual([]);
  expect(old({...result,verdicts:[{...result.verdicts[0],revision:8}]})).toEqual([]);
  await receiver.receive({...mount,sequence:2,type:"close"});
  const next = {...mount,sequence:3,incarnation:"second"};
  await receiver.receive(next);
  expect(old(result)).toEqual([]);
  const fresh = bindMountPaint(receiver,offer);
  expect(fresh(result)).toEqual([{mount:next,surface:"w",revision:7}]);
  expect(fresh(result)).toEqual([]);
  const rejected = bindMountPaint(receiver,offer);
  expect(rejected({...result,verdicts:[{surface:"w",revision:0,outcome:"rejected"}]})).toEqual([]);
});

test("worker emits only successful paints and response decoder invokes strict parser", () => {
  const route = object("🩹️ui-patch-reconciliation/🟦️.ts");
  expect(route.indexOf("bindMountPaint(this.session.mountPaintReceiver(), offer)")).toBeLessThan(route.indexOf("await this.awaitUiPatchResult(offer)"));
  expect(route.indexOf("for (const painted of acknowledgeMountPaint(result)) post(")).toBeGreaterThan(route.indexOf("assertCurrent();\n        for (const painted"));
  expect(route).toContain("receipt: offer.receipt, ...painted");
  const wire = object("🧱️worker-wire/🟦️.ts");
  expect(wire).toContain('if (parsed.kind === "browser-actor-mount-paint") return parseMountPaintReceiptV1(parsed)');
  const parser = object("🧱️worker-wire/🪟️mount/🟦️.ts");
  expect(parser).toContain("parseBrowserActorUiPatchResultV1(");
  expect(parser).toContain('bound.transition.type !== "mount" || bound.transition.windowId !== verdict.surface');
});

test("runtime wire parser preserves canonical receipt and rejects malformed or mismatched identities", async () => {
  const { Database } = await import("bun:sqlite");
  const { pathToFileURL } = await import("node:url");
  const candidate = JSON.parse(readFileSync(new URL("./🗑️generated/bim-candidate-source-1625.json",import.meta.url),"utf8"));
  const patchModule = pathToFileURL(candidate.root + "/🧰️framework/🔨️modules/🌐️browser-bundle/🩹️patch-handoff/🟦️.ts").href;
  const source = object("🧱️worker-wire/🪟️mount/🟦️.ts").replace("../../../🌐️browser-bundle/🩹️patch-handoff/🟦️.ts",patchModule);
  const { parseMountPaintReceiptV1 } = await load(source);
  const paint = {kind:"browser-actor-mount-paint",scope:{spaceId:"s",documentId:"d"},clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"1",instanceId:0,receipt:[1,0,1,1],mount:{session:"session",sequence:1,type:"mount",windowId:"w",kind:"outline",incarnation:"first"},surface:"w",revision:7};
  expect(parseMountPaintReceiptV1(paint)).toEqual(paint);
  for (const invalid of [
    {...paint,receipt:[1,0,1,1,0]},
    {...paint,receipt:[129,0,0,1,1]},
    {...paint,revision:0},
    {...paint,activationGeneration:"01"},
    {...paint,surface:"other"},
    {...paint,mount:{...paint.mount,type:"close"}},
    {...paint,mount:{...paint.mount,sequence:0}},
    {...paint,unexpected:true},
  ]) expect(() => parseMountPaintReceiptV1(invalid)).toThrow();
  const db = new Database(":memory:");
  const row = db.query("SELECT json_extract(?, '$.surface') = json_extract(?, '$.mount.windowId') AND json_extract(?, '$.mount.type') = 'mount' AS valid");
  const original = JSON.stringify(paint);
  expect(row.get(original,original,original)).toEqual({valid:1});
  const mismatch = JSON.stringify({...paint,mount:{...paint.mount,windowId:"other"}});
  expect(row.get(mismatch,mismatch,mismatch)).toEqual({valid:0});
  db.close();
});
