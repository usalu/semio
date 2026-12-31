/** 🧪 Checks guarded composition and unrelated update preservation. */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {app} from "./ifc4-rail-depth-client-candidate.ts";
import {wireAccessibilityUpdates} from "./ifc-wire-accessibility-overlay.ts";
import cases from "./ifc-wire-accessibility-cases.json";
test("overlay is composable and rejects a drifting preimage",()=>{const base=readFileSync(app,"utf8"),other="/unrelated",updates=wireAccessibilityUpdates(new Map([[app,base],[other,"retained"]]));expect(updates.get(other)).toBe("retained");const text=updates.get(app)!;expect(text).toContain("model.original.size<="+cases.maximumSourceBytes);expect(text).toContain("directrixVisible(model,wireView,directrixCache)");expect(text).toContain("document.activeElement===lowerWireStop&&fresh()");expect(()=>wireAccessibilityUpdates(new Map([[app,base+" "]]))).toThrow();expect(wireAccessibilityUpdates().get(app)).toBe(text)});
