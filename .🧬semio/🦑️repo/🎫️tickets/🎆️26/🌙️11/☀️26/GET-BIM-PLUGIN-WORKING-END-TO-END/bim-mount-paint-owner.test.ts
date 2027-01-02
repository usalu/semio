import { expect,test } from "bun:test";
import { readFileSync } from "node:fs";

test("the staged paint accessor returns only its still-current reservation child's receiver",async () => {
  const stage = new URL("./🗑️generated/bim-mount-paint-owner-stage/",import.meta.url);
  const review = readFileSync(new URL("review.json",stage));
  const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes,"hex");
  expect(sha(review)).toBe("7ddc523e424946859050ec031496477da0412ec681a3c14646ed394038085bf3");
  const { changes:[row],rosterPin,paintPin } = JSON.parse(review.toString());
  expect(sha(readFileSync(new URL("../bim-mount-roster-wire-stage/review.json",stage)))).toBe(rosterPin);
  expect(sha(readFileSync(new URL("../bim-mount-paint-stage/review.json",stage)))).toBe(paintPin);
  const code = readFileSync(new URL(row.after,stage));
  expect(sha(code)).toBe(row.after);
  const accessor = code.toString().match(/  mountPaintReceiver\(\): MountReceiver \| null \{[^}]+\}/u)?.[0];
  expect(accessor).toBeDefined();
  const js = new Bun.Transpiler({loader:"ts"}).transformSync("export default class State {\n" + accessor + "\n}");
  const module = await import("data:text/javascript;base64," + Buffer.from(js).toString("base64"));
  const state = new module.default();
  const old = {}, next = {}, receiver = {};
  state.mountOwnerChild = null;
  state.mountReceiver = receiver;
  state.ownsCurrentChild = (child: object) => child === next;
  expect(state.mountPaintReceiver()).toBeNull();
  state.mountOwnerChild = old;
  expect(state.mountPaintReceiver()).toBeNull();
  state.mountOwnerChild = next;
  expect(state.mountPaintReceiver()).toBe(receiver);
});
