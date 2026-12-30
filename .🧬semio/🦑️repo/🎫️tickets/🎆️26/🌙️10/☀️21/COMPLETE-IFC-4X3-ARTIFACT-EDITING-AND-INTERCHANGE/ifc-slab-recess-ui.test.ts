import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { appPatches, htmlPatches, applyRecessUi } from "./ifc-slab-recess-ui-patch.ts";

const base = new URL("./🗑️generated/ifc-slab-removal-draft-conflict-source/", import.meta.url);

test("R107 form seams and captured history remain guarded through staged inspection", async () => {
  const app = applyRecessUi(await readFile(new URL("0.proposed", base), "utf8"), appPatches);
  const html = applyRecessUi(await readFile(new URL("10.proposed", base), "utf8"), htmlPatches);
  for (const id of ["slab-cut-x", "slab-cut-y", "slab-cut-width", "slab-cut-length", "slab-cut-mode", "slab-cut-depth"]) {
    expect(html.includes('id="' + id + '"'), id).toBe(true);
  }
  expect(html.includes('id="slab-cut-recess" type="radio"')).toBe(true);
  for (const guard of [
    "retainedHistory ?? await IfcEditHistory.create(capturedSnapshot!",
    "await history.readSnapshot(options)",
    "source.history !== retainedHistory",
    "slabCutOwner !== owner",
    "history.revision !== revision",
    "await staged.inspect(event, snapshot); check();",
    "slabCutDepth.disabled = !slabCutRecess.checked",
  ]) expect(app.includes(guard), guard).toBe(true);
  expect(() => applyRecessUi(app, appPatches)).toThrow();
});
