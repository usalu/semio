/** 🧪 Guards the combined virtual source and explicit removals. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {updates,plan,removals,scope} from "./ifc-standalone-r366-portable.ts";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
test("combined plan binds source-owned imports and guarded deletions",()=>{
 expect(scope).toBe("ifc-standalone-authored-cap-and-focused-drop");
 expect(plan).toHaveLength(updates.size+removals.size);expect(removals.size).toBe(2);
 for(const entry of plan){const path=resolve(entry.file);expect(path.length).toBeLessThanOrEqual(256);if(entry.after===null){expect(removals.get(path)).toBe(entry.before);expect(sha(readFileSync(path,"utf8"))).toBe(entry.before);expect(updates.has(path)).toBe(false)}else{expect(sha(updates.get(path)!)).toBe(entry.after);for(const line of updates.get(path)!.split("\n"))if(/^import /.test(line))expect(line).not.toContain("🎫️tickets")}}
 const app=updates.get(appPath)!;expect(sha(app)).toBe("5ebdb87a46e9235dbe08e7f4ad6489716d76b36323ea25e771b130b6da48e6e6");expect(app).toContain("await inspectCapPanel(snapshot,owner.original,BigInt(selected),controller.signal)");expect(app).toContain("sameDiagnosticDraft(initialDraft,draft)");
});
