/** ♿ Composes verified-wire control accessibility over the installed R343 app. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {app,prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

/** 🧩 Applies guarded accessibility changes to the current or supplied app. */
export function wireAccessibilityUpdates(base:ReadonlyMap<string,string>=new Map()):Map<string,string>{
 const updates=new Map(base);let source=updates.get(app)??readFileSync(app,"utf8");
 assert.equal(createHash("sha256").update(source).digest("hex"),"b202f587d121f5ef1ac8effa72337dac1b55173bebfa4f9e97c3c7e346a87ed9","R343 app preimage");
 const replace=(before:string,after:string)=>{assert.equal(source.split(before).length,2,before);source=source.replace(before,()=>after)};
 replace("model&&model.source.edition==='IFC4X3_ADD2'&&!model.source.history&&/^\\d+$/u.test(committedEntity)","model&&model.original.size<=250000&&model.source.edition==='IFC4X3_ADD2'&&!model.source.history&&/^\\d+$/u.test(committedEntity)");
 replace("lowerWireButton.hidden=!wireEligible;lowerWireButton.disabled=locked||opening||!!lowerWireController;","lowerWireButton.hidden=!wireEligible;lowerWireButton.disabled=locked||opening||!!lowerWireController;const wireView=model&&placedPreview(model),wireActive=!!(wireEligible&&model&&wireView&&directrixCache?.kind==='advanced-wire'&&directrixVisible(model,wireView,directrixCache));lowerWireButton.setAttribute('aria-pressed',String(wireActive));");
 replace("if(lowerWireMessage==='done'&&(!directrixOn||directrixCache?.kind!=='advanced-wire'))lowerWireMessage='idle';","if(lowerWireMessage==='done'&&!wireActive)lowerWireMessage='idle';");
 replace("if(directrixOn&&directrixCache?.kind==='advanced-wire'){directrixOn=false;", "if(directrixCache?.kind==='advanced-wire'&&directrixVisible(owner,view,directrixCache)){directrixOn=false;");
 replace("}finally{if(lowerWireController===controller)lowerWireController=undefined;updateControls();}})();","}finally{const restoreFocus=lowerWireController===controller&&document.activeElement===lowerWireStop&&fresh();if(lowerWireController===controller)lowerWireController=undefined;updateControls();if(restoreFocus&&!lowerWireButton.hidden&&!lowerWireButton.disabled&&document.activeElement===document.body)lowerWireButton.focus();}})();");
 updates.set(app,source);return updates;
}
export const updates=wireAccessibilityUpdates();
const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
export const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:digest(readFileSync(file)),after:digest(text),bytes:Buffer.byteLength(text)}));
if(import.meta.main)await standaloneReleaseCommand({app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),scope:"ifc-verified-wire-accessibility",updates,plan,planFile:"ifc-standalone-r9345-plan.json"});
