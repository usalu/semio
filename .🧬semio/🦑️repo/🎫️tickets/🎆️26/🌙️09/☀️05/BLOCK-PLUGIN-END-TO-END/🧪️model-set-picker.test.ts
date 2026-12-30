import { expect,test } from "bun:test";
import { readFileSync } from "node:fs";
import { modelFileSetPickerV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🟦️.ts";
const args=[{id:"fileModelSetAsGlb",presentation:{kind:"hidden"}}];
const app:any={commands:[{id:"importAsset",args}],modes:[]};
const request={accept:".glb,.gltf,.obj,.stl,.ply",readAs:"dataUrl",multiple:false,maxFileBytes:1000,referenceAbove:100};
const choose=(overrides:any={},target=app,action="importAsset")=>modelFileSetPickerV1(target,action,{...request,...overrides});
test("a bounded declared data-url model target opens one explicit companion selection",()=>{
 expect(choose()).toEqual({accept:".glb,.gltf,.obj,.stl,.ply,.bin,.png,.jpg,.jpeg",multiple:true});
 expect(choose({accept:".GLTF,.PNG"})).toEqual({accept:".GLTF,.PNG,.bin,.jpg,.jpeg",multiple:true});
});
test("undeclared, ambiguous, unbounded and non-model requests do not widen",()=>{
 for(const row of [{readAs:"text"},{maxFileBytes:undefined},{maxFileBytes:0},{referenceAbove:undefined},{accept:".obj"}]) expect(choose(row)).toEqual({accept:row.accept??request.accept,multiple:false});
 expect(choose({},app,"foreign")).toEqual({accept:request.accept,multiple:false});
 expect(choose({}, {commands:[{id:"importAsset",args:[{id:"fileModelSetAsGlb",presentation:{kind:"input"}}]}]})).toEqual({accept:request.accept,multiple:false});
 expect(choose({}, {commands:[{id:"importAsset",args},{id:"importAsset",args}]})).toEqual({accept:request.accept,multiple:false});
});

test("both authored Block targets declare the hidden marker without changing the guest effect",()=>{
 const paths=["✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️manifest/🦀️.rs","✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs"];
 for(const path of paths){const source=readFileSync(path,"utf8");expect(source).toContain('.command_args("importMesh", block');expect(source).toMatch(/ActionArgDef::toggle\("fileModelSetAsGlb"[^\n]*\)\.hidden\(\)/);expect(source).toContain("args.extend([above, glb, set])")}
 const source=readFileSync("✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🦀️.rs","utf8");const effect=source.split("pub fn mesh_open_effect")[1]!.split("\n}")[0]!;expect(effect).toContain('read_as: Some("dataUrl".into())');expect(effect).toContain('import_action: "importMesh".into()');expect(effect).toContain("multiple: false");expect(effect).toContain("args: None");
});
