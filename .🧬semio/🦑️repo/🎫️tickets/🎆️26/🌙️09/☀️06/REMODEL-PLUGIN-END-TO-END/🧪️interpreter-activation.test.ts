import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { startsControlActivation } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/👂️dom-event-binding/🟦️.ts";
const cases = JSON.parse(readFileSync(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/♿️surface-focus/activation.json"), "utf8")) as (KeyboardEventInit & {key:string;activates:boolean})[];
describe("surface activation fixture", () => {
  it.each(cases)("recognizes keyboard case %j", ({activates, ...init}) => {
    const target = document.createElement("div");
    let actual = false;
    target.addEventListener("keydown", event => { actual = startsControlActivation(event); });
    target.dispatchEvent(new KeyboardEvent("keydown", {bubbles:true, cancelable:true, ...init}));
    expect(actual).toBe(activates);
  });
});
