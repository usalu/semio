import {expect, test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {mobileDevice} from "./e2e-journey-mobile.ts";

const source = readFileSync(join(import.meta.dir, "e2e-journey-mobile.ts"), "utf8");

test("the mobile journey emulates a narrow touch phone", () => {
  expect(mobileDevice).toEqual({viewport: {width: 412, height: 915}, isMobile: true, hasTouch: true});
});

test("the mobile journey runs in both languages with no default language", () => {
  expect(source).toContain('["en", "de"] as const');
  expect(source).not.toMatch(/locale\s*=\s*["']en["']/);
});

test("the mobile journey reaches history only through actions, never keyboard shortcuts", () => {
  expect(source).toContain('clickAction("undo")');
  expect(source).toContain('clickAction("redo")');
  expect(source).not.toMatch(/keyboard\.press/);
});

test("the mobile journey activates the grid by touch and checks the saved file against the third-party oracle", () => {
  expect(source).toContain("mode-dock-tab-root-framework.window.table");
  expect(source).toContain(".tap()");
  expect(source).toContain("oracle(savedPath)");
});
