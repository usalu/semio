import { editIfcDemoNameCandidateV1 } from "./ifc-native-action-candidate";
import { detailsControlId } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🏃️browser/🎯️details/🟦️.ts";
import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { openedInputCandidateV1 } from "./ifc-opened-input-candidate";
import { ifcEditCheckpointsV1 } from "./ifc-edit-witness";
import { editWitnessCompleteV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🟦️.ts";

test("real page input readback composes with the existing opened verifier", async () => {
  const browser = await chromium.launch({ headless: true });
  const a = await browser.newPage(), b = await browser.newPage(), signal = new AbortController().signal;
  const left = openedInputCandidateV1(a, signal), right = openedInputCandidateV1(b, signal);
  try {
    await Promise.all([a.setContent('<input id="name">'), b.setContent('<input id="name">')]);
    const stages = ["initial", "after-a", "after-b", "after-a-undo", "after-b-undo", "after-b-redo", "reload"];
    const names = ["Original", "A", "B", "B", "Original", "B", "B"];
    const id = "0BBBBBBBBBBBBBBBBBBBBB", rows = [];
    for (let i = 0; i < stages.length; i++) {
      await Promise.all([left.fill("#name", names[i]), right.fill("#name", names[i])]);
      const [x, y] = await Promise.all([left.inputValue("#name"), right.inputValue("#name")]);
      rows.push({ stage: stages[i], spaceId: "space", documentId: "document", a: { globalId: id, kind: "IFCWALL", name: x }, b: { globalId: id, kind: "IFCWALL", name: y } });
    }
    expect(editWitnessCompleteV1(rows, "space", "document")).toBe(true);
    expect(ifcEditCheckpointsV1({ spaceId: "space", documentId: "document", globalId: id, baseline: "Original", authoredA: "A", authoredB: "B", rows })).toBe(true);
    const key = detailsControlId("/entities/15/args/2/value", "text");
    await a.setContent(`<div id="surface"><div role="tree"><input data-ui-node-key="${key}" value="Demo Wall"></div></div>`);
    await a.evaluate(() => { (window as any).events = []; document.querySelector("input")!.addEventListener("keydown", e => { if (e.key === "Enter") (window as any).events.push("enter"); }); document.querySelector("input")!.addEventListener("blur", () => (window as any).events.push("blur")); });
    await editIfcDemoNameCandidateV1(left, "#surface", "Demo Wall", "Renovated Wall");
    expect(await a.evaluate(() => (window as any).events)).toEqual(["enter", "blur"]);
    await expect(editIfcDemoNameCandidateV1(left, "#surface", "Demo Wall", "Other")).rejects.toThrow("preimage");
    await expect(left.fill(`[data-ui-node-key="${key}"]`, "x".repeat(8193))).rejects.toThrow("bound");
    await a.setContent('<input class="same"><input class="same">');
    await expect(left.inputValue(".same")).rejects.toThrow("exactly one");
    await left.finish(); expect(() => left.inputValue(".same")).toThrow("closed");
  } finally { await Promise.allSettled([left.finish(), right.finish()]); await browser.close(); }
}, 60000);
