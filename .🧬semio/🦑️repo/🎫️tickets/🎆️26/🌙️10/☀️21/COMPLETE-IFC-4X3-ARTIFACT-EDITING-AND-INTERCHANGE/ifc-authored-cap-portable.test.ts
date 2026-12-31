/** 🧪 Guards the virtual source ownership plan and its separate preview status. */
import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {portableCapUpdates,sourcePlan} from "./ifc-authored-cap-portable.ts";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
test("R364 delta owns its geometry helpers and carries no ticket imports",()=>{
 const plan=sourcePlan(),updates=portableCapUpdates(),changed=plan.filter(p=>p.after!==null),removed=plan.filter(p=>p.after===null);
 expect(plan).toHaveLength(7);expect(removed).toHaveLength(2);expect(removed.every(p=>p.before!==null)).toBe(true);
 for(const entry of changed){const source=updates.get(resolve(entry.file));expect(source).toBeDefined();for(const line of source!.split("\n"))if(/^import /.test(line))expect(line).not.toContain("🎫️tickets");expect(source).not.toContain("./ifc-axis-aligned-advanced-cap.ts");expect(source).not.toContain("./ifc-straight-advanced-boundary.ts");}
 const app=updates.get(appPath)!;expect(app).toContain("progress:()=>current()");expect(app).toContain("placement and style unvalidated");expect(app).toContain("Solid and remaining trims unvalidated");expect(app).toContain("await inspectCapPanel(snapshot,owner.original,BigInt(selected),controller.signal)");expect(app).not.toContain("BigInt(selected),115n");
});
