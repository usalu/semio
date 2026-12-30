import { test, expect } from "bun:test";
import fixture from "./poc-focus-fixture.json" with { type: "json" };
import { validEditorFocus } from "./poc-focus.mjs";
import { parseSmokeArgs } from "./poc-smoke-options.mjs";
test("editor focus has a solid inset 2px profile inside the viewport",()=>{for(const row of fixture) expect(validEditorFocus(row),row.name).toBe(row.valid);});
test("the keyboard focus flag is opt-in and independent",()=>{expect(parseSmokeArgs(["trial"]).editorFocus).toBe(false);expect(parseSmokeArgs(["trial","--editor-focus","--svg"]).editorFocus).toBe(true);});
