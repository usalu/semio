/** 🧪 Admits only the complete installed predecessor source cut. */
import {expect,test} from "bun:test";
import {capturePositiveEditorBase,currentPositiveEditorBase} from "./ifc-positive-editor-base.ts";
test("exact R370 postimages are captured; missing, mixed and reintroduced files fail",()=>{
 const rows=currentPositiveEditorBase(),read=(path:string)=>rows.get(path);expect(rows.size).toBe(20);expect(capturePositiveEditorBase(read).size).toBe(20);
 const key=[...rows.keys()][0]!;expect(()=>capturePositiveEditorBase(path=>path===key?undefined:read(path))).toThrow();expect(()=>capturePositiveEditorBase(path=>path===key?read(path)+"x":read(path))).toThrow();expect(()=>capturePositiveEditorBase(path=>read(path)??"reintroduced")).toThrow();
});
