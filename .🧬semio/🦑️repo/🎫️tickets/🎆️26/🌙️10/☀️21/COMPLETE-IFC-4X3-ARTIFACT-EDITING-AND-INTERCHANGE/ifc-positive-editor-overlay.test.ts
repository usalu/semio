/** 🧪 Guards the actual standalone render and retained-face integration anchors. */
import {expect,test} from "bun:test";
import {currentPositiveEditorBase} from "./ifc-positive-editor-base.ts";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {positiveEditorUpdates,renderPath} from "./ifc-positive-editor-overlay.ts";

test("exact editor base admits late scoped authority and guarded retained faces",()=>{
 const updates=positiveEditorUpdates(currentPositiveEditorBase()),app=updates.get(appPath)!,render=updates.get(renderPath)!;
 expect(app).toContain("positiveEditorPreviews.get(view)");expect(app).toContain("source.history?.revision");expect(app).toContain("texturePreviewSource(current.original");expect(app).toContain("sameFrameInput(input,frameInput())");
 expect(render).toContain("positiveFace");expect(render).toContain("positive?.select(face)");expect(render).toContain("paintPreviewFaces");expect(()=>positiveEditorUpdates(updates)).toThrow();
});
