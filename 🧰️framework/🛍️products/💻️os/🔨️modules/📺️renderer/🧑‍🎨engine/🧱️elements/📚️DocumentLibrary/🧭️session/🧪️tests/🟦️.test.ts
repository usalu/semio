import { describe, expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import cases from "./🔣️.json";
import { createStartSignsV1 } from "../🟦️.ts";
import { documentActivityForRootV1 } from "../🪟️activity/🟦️.ts";

const documentSignsV1 = (root: object) => documentActivityForRootV1(root).currentSignsV1();

describe("document signs", () => {
  for (const sample of cases) test(sample.outcome, () => {
    const signs = createStartSignsV1();
    const report = signs.report();
    report[sample.outcome as "confirm" | "fail" | "dismiss"]();
    expect(signs.hasAnswered()).toBe(sample.answered);
  });
  test("isolates owners and presents once", async () => {
    const first = {};
    const second = {};
    const a = documentSignsV1(first);
    const b = documentSignsV1(second);
    expect(documentSignsV1(first)).toBe(a);
    expect(a).not.toBe(b);
    a.present();
    await a.presented;
    a.report().confirm();
    expect(b.hasAnswered()).toBe(false);
  });
  test("isolates owners like independent DOM event targets", () => {
    const { window } = new JSDOM();
    const first = new window.EventTarget();
    const second = new window.EventTarget();
    let answered = false;
    second.addEventListener("confirmed", () => { answered = true; });
    first.dispatchEvent(new window.Event("confirmed"));
    const a = documentSignsV1(first);
    const b = documentSignsV1(second);
    a.report().confirm();
    expect(b.hasAnswered()).toBe(answered);
    window.close();
  });
  test("settles each report once", () => {
    const signs = createStartSignsV1();
    const report = signs.report();
    report.fail();
    report.confirm();
    expect(signs.hasAnswered()).toBe(false);
  });
});
