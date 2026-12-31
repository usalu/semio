/** 🧪 Virtual app splice is gated to the matching IFC2X3 session. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {labelAppOverlayV1} from "./native-private-label-app-overlay";
const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
test("app capability is scoped to the real selected IFC2X3 session",async()=>{
 const raw=await Bun.file(path).text(),next=labelAppOverlayV1(raw);
 expect(next).toContain('current.source.edition!=="IFC2X3"');expect(next).toContain("current.source.session!==session");
 expect(next).toContain("session.applyPrivateLabelDraftV1");expect(next).toContain("showEditionEdit(current,applied,edit)");
 expect(()=>labelAppOverlayV1(raw+" ")).toThrow();
});
