import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
export const sourceFile=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
export const preimage="d85cc8360bc32eb306a6eb5f64ffd38dd67a8aa6dcee8f16a98b7ef4eb655750";
export function duplicateDraftSource(input:string):string {
 const rep=(a:string,b:string)=>{if(input.split(a).length!==2)throw Error("Duplicate draft anchor: "+a.slice(0,100));input=input.replace(a,b);};
 rep('  const offset = { x: duplicateX.valueAsNumber, y: duplicateY.valueAsNumber };',`  const version = formDraftVersions.get(duplicateWallForm) ?? 0;
  const submitted = [duplicateX.value, duplicateY.value, duplicateX.validity.badInput, duplicateY.validity.badInput] as const;
  const consume = (edit: IfcEditEvent | undefined) => {
    if (edit && model === current && (formDraftVersions.get(duplicateWallForm) ?? 0) === version && duplicateX.value === submitted[0] && duplicateY.value === submitted[1] && duplicateX.validity.badInput === submitted[2] && duplicateY.validity.badInput === submitted[3] && dirtySelectionForms.delete(duplicateWallForm)) {
      diagnosticDraftEpoch++;
      reconcileUnloadProtection();
    }
  };
  const offset = { x: duplicateX.valueAsNumber, y: duplicateY.valueAsNumber };`);
 rep('      staged.publish(); showEdit(current,history,edit);\n    });\n    return;\n  }\n  void operate("applying", async control => {\n    const options = editControl(control);\n    const snapshot = source.history ? await source.history.readSnapshot(options) : source.snapshot;\n    const diff = await duplicateIfc4x3WallDiff','      staged.publish(); showEdit(current,history,edit); consume(edit);\n    });\n    return;\n  }\n  void operate("applying", async control => {\n    const options = editControl(control);\n    const snapshot = source.history ? await source.history.readSnapshot(options) : source.snapshot;\n    const diff = await duplicateIfc4x3WallDiff');
 rep('    const diff = await duplicateIfc4x3WallDiff(snapshot, { wallId: selected.id, offset, guid: newIfcGlobalId() }, control);\n    const history = source.history ?? await IfcEditHistory.create(snapshot, "persistedLocal", options);\n    const staged = stageEdit(current, control);\n    const edit = await history.executeAsync({ mutation: "applyDiff", diff }, history.revision, options, staged.inspect);\n    staged.publish();\n    showEdit(current, history, edit);','    const diff = await duplicateIfc4x3WallDiff(snapshot, { wallId: selected.id, offset, guid: newIfcGlobalId() }, control);\n    const history = source.history ?? await IfcEditHistory.create(snapshot, "persistedLocal", options);\n    const staged = stageEdit(current, control);\n    const edit = await history.executeAsync({ mutation: "applyDiff", diff }, history.revision, options, staged.inspect);\n    staged.publish();\n    showEdit(current, history, edit);\n    consume(edit);');
 return input;
}
export function register(){const before=readFileSync(sourceFile,"utf8");if(createHash("sha256").update(before).digest("hex")!==preimage)throw Error("Duplicate draft preimage changed");const content=duplicateDraftSource(before);plugin({name:"duplicate-draft",setup(build){build.onLoad({filter:/app[.]ts$/},args=>args.path===sourceFile?{contents:content,loader:"ts",resolveDir:dirname(sourceFile)}:undefined);}});}
