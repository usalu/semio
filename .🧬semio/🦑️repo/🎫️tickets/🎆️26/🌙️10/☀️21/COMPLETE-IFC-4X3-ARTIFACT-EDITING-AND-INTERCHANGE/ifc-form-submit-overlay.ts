import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
export const sourceFile=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
export const preimage="2dfdf9cba707ee1f20db9baea6c33f44bd282e528ff261236b837ff358dca557";
export function formSubmitSource(input:string):string {
 const rep=(a:string,b:string)=>{if(input.split(a).length!==2)throw Error("Form submission anchor: "+a.slice(0,100));input=input.replace(a,b);};
 rep('type DiagnosticDraftSnapshot={controls:',`function captureSubmittedForm(current:Model,form:HTMLFormElement) {
 const version=formDraftVersions.get(form)??0;
 const controls=()=>Array.from(form.elements).filter((node):node is DraftControl=>node instanceof HTMLInputElement||node instanceof HTMLTextAreaElement||node instanceof HTMLSelectElement);
 const rows=controls().map(node=>({node,value:node.value,checked:node instanceof HTMLInputElement&&node.checked,bad:node instanceof HTMLInputElement&&node.validity.badInput}));
 const fresh=()=>{const now=controls();return model===current&&(formDraftVersions.get(form)??0)===version&&now.length===rows.length&&rows.every((row,index)=>row.node===now[index]&&row.value===row.node.value&&row.checked===(row.node instanceof HTMLInputElement&&row.node.checked)&&row.bad===(row.node instanceof HTMLInputElement&&row.node.validity.badInput));};
 const consume=(edit:IfcEditEvent|undefined)=>{if(edit&&fresh()&&dirtySelectionForms.delete(form)){diagnosticDraftEpoch++;reconcileUnloadProtection();}};
 return {fresh,consume};
}
type DiagnosticDraftSnapshot={controls:`);
 rep('  const propertyName = propertyCreateName.value.trim();\n  void operate("applying", async control => {','  const propertyName = propertyCreateName.value.trim();\n  const submitted = captureSubmittedForm(current, propertyCreateForm);\n  void operate("applying", async control => {');
 rep('    const staged = stageEdit(current, control, { property });\n    const edit = await history.executeAsync({ mutation: "applyDiff", diff }, history.revision, options, staged.inspect);','    const staged = stageEdit(current, control, { property });\n    const edit = await history.executeAsync({ mutation: "applyDiff", diff }, history.revision, options, async (event, snapshot) => { await staged.inspect(event, snapshot); control.signal.throwIfAborted(); if (!submitted.fresh()) throw new Error("property.stale"); });');
 rep('    propertyCreateName.value = "";\n    propertyCreateValue.value = "";','    if (edit && submitted.fresh()) {\n      submitted.consume(edit);\n      propertyCreateName.value = "";\n      propertyCreateValue.value = "";\n    }');
 rep('  if (target && input.position.x === target.position.x && input.position.y === target.position.y && input.position.z === target.position.z &&\n    input.length === target.length && input.thickness === target.thickness && input.height === target.height) return;\n  void operate("applying", async control => {','  if (target && input.position.x === target.position.x && input.position.y === target.position.y && input.position.z === target.position.z &&\n    input.length === target.length && input.thickness === target.thickness && input.height === target.height) return;\n  const submitted = captureSubmittedForm(current, openingForm);\n  void operate("applying", async control => {');
 rep('    const staged = stageEdit(current, control, target ? { product: String(target.hostId), openingRelation: target.relationId } : {});\n    const edit = await history.executeAsync({ mutation: "applyDiff", diff }, revision, options, staged.inspect);','    const staged = stageEdit(current, control, target ? { product: String(target.hostId), openingRelation: target.relationId } : {});\n    const edit = await history.executeAsync({ mutation: "applyDiff", diff }, revision, options, async (event, snapshot) => { await staged.inspect(event, snapshot); control.signal.throwIfAborted(); if (!submitted.fresh()) throw new Error("opening.stale"); });');
 rep('      current.openingWork = Math.max(current.openingWork ?? 0, 8_000_000);\n    }\n    showEdit(current, history, edit);\n  });\n};','      current.openingWork = Math.max(current.openingWork ?? 0, 8_000_000);\n    }\n    showEdit(current, history, edit);\n    submitted.consume(edit);\n  });\n};');
 return input;
}
export function register(){const before=readFileSync(sourceFile,"utf8");if(createHash("sha256").update(before).digest("hex")!==preimage)throw Error("Form submission preimage changed");const content=formSubmitSource(before);plugin({name:"form-submit",setup(build){build.onLoad({filter:/app[.]ts$/},args=>args.path===sourceFile?{contents:content,loader:"ts",resolveDir:dirname(sourceFile)}:undefined);}});}
