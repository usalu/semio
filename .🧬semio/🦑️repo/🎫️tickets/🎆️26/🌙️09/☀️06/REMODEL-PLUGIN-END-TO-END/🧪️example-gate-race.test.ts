import { expect, test } from "bun:test";
import Ajv from "ajv";
import { SupersedeGateV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts";
import expected from "./🧫️example-gate-race.json";

const tick = () => new Promise(resolve => setTimeout(resolve, 0));
test("a replaced example retires its own prompt before the next choice", async () => {
  expect(new Ajv().validate({ type: "object", required: ["first", "second", "foreign"], additionalProperties: false, properties: Object.fromEntries(["first", "second", "foreign"].map(key => [key, { enum: ["cancelled", "continued", "refused"] }])) }, expected)).toBe(true);
  const gate = new SupersedeGateV1(), first = new AbortController(), second = new AbortController();
  gate.connect({ document: async () => ({name:"unsaved"}), save: async () => "saved" });
  const older = gate.allow(first.signal); await tick();
  const oldPrompt = gate.current(); expect(oldPrompt).not.toBeNull();
  expect(await gate.allow(new AbortController().signal)).toBe(expected.foreign === "continued");
  first.abort();
  const newer = gate.allow(second.signal); await tick();
  expect(gate.current()).not.toBeNull(); expect(gate.current()).not.toBe(oldPrompt);
  oldPrompt!.answer("continue"); gate.current()!.answer("continue");
  expect(await older).toBe(expected.first === "continued");
  expect(await newer).toBe(expected.second === "continued");
  expect(gate.current()).toBeNull();
});


test("aborting the owner during a save retires the prompt and blocks its handoff", async () => {
  const gate = new SupersedeGateV1(), owner = new AbortController();
  let finish!: (value: "saved") => void;
  gate.connect({ document: async () => ({name:"unsaved"}), save: () => new Promise(resolve => { finish = resolve; }) });
  const pending = gate.allow(owner.signal); await tick();
  gate.current()!.answer("save"); await tick(); owner.abort();
  expect(await pending).toBe(false); finish("saved"); await tick();
  expect(gate.current()).toBeNull();
  const already = new AbortController(); already.abort();
  expect(await gate.allow(already.signal)).toBe(false);
});

test("aborting during the risk read releases the gate and ignores the stale result", async () => {
  const gate = new SupersedeGateV1(), first = new AbortController(), second = new AbortController();
  let finish!: (value: {name: string}) => void;
  let calls = 0;
  gate.connect({ document: () => ++calls === 1 ? new Promise(resolve => { finish = resolve; }) : Promise.resolve({name:"current"}), save: async () => "saved" });
  const older = gate.allow(first.signal); await tick(); first.abort();
  const newer = gate.allow(second.signal); await tick();
  const prompt = gate.current(); expect(prompt?.name).toBe("current");
  finish({name:"stale"}); await tick(); expect(gate.current()).toBe(prompt);
  prompt!.answer("continue"); expect(await older).toBe(false); expect(await newer).toBe(true);
});
