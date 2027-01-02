import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
test("no partial or empty refresh provides a witness issuer", () => {
 const root = new URL("./🗑️generated/", import.meta.url);
 const version = JSON.parse(readFileSync(new URL("bim-surface-refresh-version-stage/review.json", root), "utf8"));
 const source = readFileSync(new URL("bim-surface-refresh-version-stage/" + version.changes[0].after, root), "utf8");
 const coherence = JSON.parse(readFileSync(new URL("bim-pane-global-view-coherence-stage/review.json", root), "utf8"));
 const row = coherence.changes.find((row: {path:string}) => row.path.endsWith("refresh-coherence.rs"));
 const witness = readFileSync(new URL("bim-pane-global-view-coherence-stage/" + row.after, root), "utf8");
 expect(source).toContain("if view.is_none()&&self.admission.is_none(){if paid(cx,demand::<u8>())?{self.phase=8}");
 expect(source).toContain("else if view.is_some(){let d=source.next_close_demand(body)?");
 expect(source).toContain("if cx.is_cancelled(){return Err(");
 expect(source).toContain("registry.version=version;*self.displaced=Some((registry.slots[self.slot].take()");
 expect(source).toContain("registry.version=version;");
 expect(witness).toContain("const PANE_GLOBAL_COHERENCE_ENABLED: bool = false;");
 expect(witness).not.toContain("impl PaneGlobalViewWitness");
});
