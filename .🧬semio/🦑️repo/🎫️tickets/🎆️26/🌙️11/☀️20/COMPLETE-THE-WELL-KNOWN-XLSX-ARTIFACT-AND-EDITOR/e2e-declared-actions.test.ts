import {expect, test} from "bun:test";
import {readdirSync, readFileSync} from "node:fs";
import {join} from "node:path";
import fixture from "./e2e-declared-actions.json";

const sources = readdirSync(import.meta.dir)
  .filter((name) => /^e2e-.*\.ts$/.test(name) && !name.endsWith(".test.ts"))
  .map((name) => readFileSync(join(import.meta.dir, name), "utf8"));
const referenced = (id: string) => sources.some((text) => text.includes(id));
const uncovered = ["exempt", "unsupported", "advanced", "blocked"];

test("every declared action is unique and classified", () => {
  const ids = fixture.actions.map((action) => action.id);
  expect(new Set(ids).size).toBe(ids.length);
  expect(ids.length).toBe(39);
  for (const action of fixture.actions) expect(["e2e", ...uncovered]).toContain(action.coverage);
});

test("an action is claimed as e2e covered exactly when an e2e script references it", () => {
  for (const action of fixture.actions) {
    if (action.coverage === "e2e") expect(referenced(action.id), action.id).toBe(true);
    else expect(referenced(action.id) && action.coverage !== "exempt", action.id).toBe(false);
  }
});

test("every uncovered action carries a reason", () => {
  for (const action of fixture.actions) {
    if (action.coverage !== "e2e") expect((action as {reason?: string}).reason?.length ?? 0, action.id).toBeGreaterThan(10);
  }
});
