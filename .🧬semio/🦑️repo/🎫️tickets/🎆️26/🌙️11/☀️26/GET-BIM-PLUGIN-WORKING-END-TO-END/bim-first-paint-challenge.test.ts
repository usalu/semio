import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
const dir = new URL("./🗑️generated/bim-first-paint-challenge-stage/", import.meta.url);
const review = JSON.parse(readFileSync(new URL("review.json", dir), "utf8"));
const source = (suffix: string) => {
  const row = review.changes.find((row: {path:string}) => row.path.endsWith(suffix));
  expect(row).toBeDefined();
  const value = readFileSync(new URL(row.after, dir), "utf8");
  expect(Bun.SHA256.hash(value, "hex")).toBe(row.after);
  return value;
};
const load = async () => {
  const candidate = JSON.parse(readFileSync(new URL("./🗑️generated/bim-candidate-source-1625.json", import.meta.url), "utf8"));
  const patch = pathToFileURL(candidate.root + "/🧰️framework/🔨️modules/🌐️browser-bundle/🩹️patch-handoff/🟦️.ts").href;
  const text = source("🧱️worker-wire/🪟️mount/🟦️.ts").replace("../../../🌐️browser-bundle/🩹️patch-handoff/🟦️.ts", patch);
  return import("data:text/javascript;base64," + Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(text)).toString("base64"));
};
test("exact challenge and confirmation follow the current mount and acknowledged binding", async () => {
  const { MountReceiver, MountPaintChallenges, parseMountPaintChallengeV1 } = await load();
  const receiver = new MountReceiver("session", async () => {});
  let current = true;
  const authority = new MountPaintChallenges(receiver, () => current, 2);
  const mount = {session:"session",sequence:1,type:"mount",windowId:"w",kind:"outline",incarnation:"one"};
  const binding = {scope:{spaceId:"s",documentId:"d"},clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"1",instanceId:0,receipt:[1,0,1,1],mount,surface:"w",revision:7};
  expect(authority.issue(binding)).toBeNull();
  await receiver.receive(mount);
  const challenge = authority.issue(binding)!;
  expect(authority.issue(binding)).toEqual(challenge);
  expect(parseMountPaintChallengeV1(challenge, challenge.kind)).toEqual(challenge);
  const ack = {...challenge,kind:"browser-actor-mount-paint-challenge-ack"};
  expect(authority.acknowledge({...ack,receipt:[1,0,1,2]})).toBeNull();
  expect(authority.acknowledge({...ack,challenge:"999"})).toBeNull();
  expect(receiver.admits(mount,7)).toBe(false);
  current = false;
  expect(authority.acknowledge(ack)).toBeNull();
  expect(receiver.admits(mount,7)).toBe(false);
  current = true;
  const confirmed = {...challenge,kind:"browser-actor-mount-paint-challenge-confirmed"};
  expect(authority.acknowledge(ack)).toEqual(confirmed);
  expect(authority.acknowledge(ack)).toEqual(confirmed);
  expect(receiver.admits(mount,7)).toBe(true);
  await receiver.receive({...mount,sequence:2,type:"close"});
  expect(authority.acknowledge(ack)).toBeNull();
  const next = {...mount,sequence:3,incarnation:"two"};
  await receiver.receive(next);
  const second = authority.issue({...binding,mount:next})!;
  expect(second.challenge).not.toBe(challenge.challenge);
  expect(authority.acknowledge(ack)).toBeNull();
  expect(receiver.admits(next,7)).toBe(false);
  expect(authority.acknowledge({...second,kind:"browser-actor-mount-paint-challenge-ack"})).toEqual({...second,kind:"browser-actor-mount-paint-challenge-confirmed"});
  authority.retire(next);
  expect(authority.acknowledge({...second,kind:"browser-actor-mount-paint-challenge-ack"})).toBeNull();
});
test("codec rejects noncanonical data and routes all three directions", async () => {
  const { parseMountPaintChallengeV1 } = await load();
  const message = {kind:"browser-actor-mount-paint-challenge",scope:{spaceId:"s",documentId:"d"},clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"1",instanceId:0,receipt:[1,0,1,1],mount:{session:"session",sequence:1,type:"mount",windowId:"w",kind:"outline",incarnation:"one"},surface:"w",revision:7,challenge:"1"};
  for (const invalid of [{...message,challenge:"01"},{...message,challenge:"0"},{...message,surface:"other"},{...message,receipt:[1,0,1,1,0]},{...message,extra:true}]) expect(() => parseMountPaintChallengeV1(invalid,message.kind)).toThrow();
  const wire = source("🧱️worker-wire/🟦️.ts");
  for (const kind of ["browser-actor-mount-paint-challenge", "browser-actor-mount-paint-challenge-ack", "browser-actor-mount-paint-challenge-confirmed"]) expect(wire).toContain(kind);
});

test("SQLite independently compares all challenged owner, receipt and mount fields", async () => {
  const { Database } = await import("bun:sqlite");
  const db = new Database(":memory:");
  const equal = db.query("SELECT json_remove(?, '$.kind') = json_remove(?, '$.kind') AS valid");
  const original = {kind:"browser-actor-mount-paint-challenge",scope:{spaceId:"s",documentId:"d"},clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"1",instanceId:0,receipt:[1,0,1,1],mount:{session:"session",sequence:1,type:"mount",windowId:"w",kind:"outline",incarnation:"one"},surface:"w",revision:7,challenge:"1"};
  const offered = JSON.stringify(original);
  expect(equal.get(offered,JSON.stringify({...original,kind:"browser-actor-mount-paint-challenge-ack"}))).toEqual({valid:1});
  for (const changed of [{...original,challenge:"2"},{...original,receipt:[1,0,1,2]},{...original,revision:8},{...original,mount:{...original.mount,incarnation:"two"}},{...original,scope:{...original.scope,documentId:"other"}}]) expect(equal.get(offered,JSON.stringify(changed))).toEqual({valid:0});
  db.close();
});
test("bounded slots refuse extra mounts and release only the exact retired mount", async () => {
  const { MountReceiver, MountPaintChallenges } = await load();
  const receiver = new MountReceiver("session", async () => {});
  const authority = new MountPaintChallenges(receiver, () => true, 1);
  const a = {session:"session",sequence:1,type:"mount",windowId:"a",kind:"outline",incarnation:"one"};
  const b = {...a,windowId:"b"};
  await receiver.receive(a);
  await receiver.receive(b);
  const binding = {scope:{spaceId:"s",documentId:"d"},clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"1",instanceId:0,receipt:[1,0,1,1],mount:a,surface:"a",revision:7};
  const first = authority.issue(binding)!;
  authority.retire({...a,incarnation:"different"});
  expect(authority.issue({...binding,mount:b,surface:"b"})).toBeNull();
  authority.retire(a);
  const second = authority.issue({...binding,mount:b,surface:"b"})!;
  expect(second.challenge).not.toBe(first.challenge);
  expect(authority.acknowledge({...first,kind:"browser-actor-mount-paint-challenge-ack"})).toBeNull();
});

test("language-independent challenge vectors use the canonical decoder", async () => {
  const { parseMountPaintChallengeV1 } = await load();
  const vectors = JSON.parse(readFileSync(new URL("./bim-first-paint-challenge.vectors.json", import.meta.url), "utf8"));
  for (const {valid,message} of vectors) {
    if (valid) expect(parseMountPaintChallengeV1(message,message.kind)).toEqual(message);
    else expect(() => parseMountPaintChallengeV1(message,message.kind)).toThrow();
  }
});
