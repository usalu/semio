import { expect, test } from "bun:test";
import { difference, union } from "lodash-es";
import scenarios from "./🔣️visibility.json";

test("visibility scenarios match lodash set operations", () => {
  let hidden: string[] = [];
  for (const step of scenarios) {
    hidden = step.visible ? difference(hidden, [step.id]) : union(hidden, [step.id]);
    expect(hidden).toEqual(step.hidden);
  }
});
