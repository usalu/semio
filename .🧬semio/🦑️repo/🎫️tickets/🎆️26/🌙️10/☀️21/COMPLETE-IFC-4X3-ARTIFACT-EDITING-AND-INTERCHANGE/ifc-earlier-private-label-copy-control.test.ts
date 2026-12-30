import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { makeFixture } from "./ifc-earlier-private-label-fixture.ts";
import { plugin } from "./ifc-earlier-private-label-shadow.ts";

Bun.plugin(plugin);
const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards");
for (const edition of ["IFC4", "IFC2X3"] as const) test(`${edition} chunked copy fences cancel, concurrent revision and history`, async () => {
 const dir = edition === "IFC4" ? "4️⃣4/🪆️subsets/✳️any" : "🔖️2x3/🪆️subsets/🧱️base";
 const io = await import(resolve(root, dir, "🚪️io/🟦️.ts"));
 const module = await import(resolve(root, dir, edition === "IFC4" ? "🚪️io/name-owner.ts" : "🚪️io/🪟️details/name-owner.ts"));
 let source = await makeFixture(edition), end = source.lastIndexOf("ENDSEC;");
 source = source.slice(0, end) + Array.from({ length: 300 }, (_, i) => `#${10000 + i}=IFCPROPERTYSINGLEVALUE('f',$,IFCLABEL('v'),$);\n`).join("") + source.slice(end);
 const snapshot = edition === "IFC4" ? io.decodeIfc4(source) : io.decodeIfc2x3(source), Owner = edition === "IFC4" ? module.Ifc4NameOwner : module.Ifc2x3NameOwner;
 const owner = new Owner(snapshot), product = edition === "IFC4" ? 30n : 17n, request = { product, set: 9002n, relation: 9003n, property: 9001n, value: "Edited" };
 const control = (fn: () => void = () => {}) => { const abort = new AbortController(); let copies = 0; return { abort, copies: () => copies, value: { signal: abort.signal, yieldControl: async () => {}, progress: (phase: string) => { if (phase === "edition-label-copy" && ++copies === 1) fn(); } } }; };
 let before = owner.snapshot(), revision = owner.revision, ctl = control(() => ctl.abort.abort());
 await expect(owner.setPrivateLabel(revision, request, ctl.value)).rejects.toThrow(); expect(ctl.copies()).toBe(1); expect(owner.revision).toBe(revision); expect(owner.snapshot()).toEqual(before); expect(owner.canUndo).toBe(false);
 ctl = control(() => owner.setName(revision, product, "Raced"));
 await expect(owner.setPrivateLabel(revision, request, ctl.value)).rejects.toThrow(); expect(ctl.copies()).toBe(1); expect(owner.revision).not.toBe(revision);
 owner.undo(owner.revision); expect(owner.snapshot()).toEqual(before);
 revision = owner.revision; ctl = control(); await owner.setPrivateLabel(revision, request, ctl.value); expect(ctl.copies()).toBeGreaterThan(0);
 before = owner.snapshot(); revision = owner.revision; ctl = control(() => ctl.abort.abort());
 await expect(owner.undoControlled(revision, ctl.value)).rejects.toThrow(); expect(owner.revision).toBe(revision); expect(owner.snapshot()).toEqual(before); expect(owner.canUndo).toBe(true);
 ctl = control(); await owner.undoControlled(revision, ctl.value); before = owner.snapshot(); revision = owner.revision; ctl = control(() => ctl.abort.abort());
 await expect(owner.redoControlled(revision, ctl.value)).rejects.toThrow(); expect(owner.revision).toBe(revision); expect(owner.snapshot()).toEqual(before); expect(owner.canRedo).toBe(true);
});
