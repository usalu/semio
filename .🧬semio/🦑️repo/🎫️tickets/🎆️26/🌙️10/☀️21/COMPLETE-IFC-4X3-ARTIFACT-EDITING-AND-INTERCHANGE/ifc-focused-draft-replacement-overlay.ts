/** 🔒 Settles initial modal focus before fencing the existing replacement draft. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {updates as prior} from "./ifc-standalone-r364-portable";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command";
const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts"),root=dirname(app),base=prior.get(app)!;
const hash=(value:string)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(base),"94983e9366708ae93701d7abe45614a67244b788ad47e6d232783ff608d80758");
const before=`  const draft=captureDiagnosticDraft(),documentText=documentName.value;
  if(!draft||documentText.length>diagnosticDraftLimit){setStatus("draftReplacementLimit");return;}
  pendingReplacement = { current: model, edit: editIdentity, textEpoch: textDraftEpoch, draftEpoch:diagnosticDraftEpoch,draft,documentText,selected:entity.value,view:model.typePreview?.view??placedPreview(model),generation:pickGeneration,language:locale,read,origin };
 replaceModel.returnValue = "";
 replaceModel.showModal();
 replaceKeep.focus();`;
const after=`  const initialDraft=captureDiagnosticDraft(),documentText=documentName.value;
  if(!initialDraft||documentText.length>diagnosticDraftLimit){setStatus("draftReplacementLimit");return;}
  const current=model,edit=editIdentity,selected=entity.value,view=current.typePreview?.view??placedPreview(current),generation=pickGeneration,language=locale,opening=operation;
  replaceModel.returnValue = "";
  replaceModel.showModal();
  replaceKeep.focus();
  const draft=captureDiagnosticDraft();
  if(!replaceModel.open||pendingReplacement||model!==current||editIdentity!==edit||entity.value!==selected||(current.typePreview?.view??placedPreview(current))!==view||pickGeneration!==generation||locale!==language||documentName.value!==documentText||!draft||!sameDiagnosticDraft(initialDraft,draft)||diagnosticDialog.open||draftChooser.open||recoveryPanel.isOpen()||(operation&&!(operation===opening&&operation.kind==="opening"&&operation.controller.signal.aborted))){
   if(replaceModel.open)replaceModel.close();
   if(origin.isConnected&&!("disabled" in origin&&origin.disabled))origin.focus();else canvas.focus();
   return;
  }
  pendingReplacement={current,edit,textEpoch:textDraftEpoch,draftEpoch:diagnosticDraftEpoch,draft,documentText,selected,view,generation,language,read,origin};`;
assert.equal(base.split(before).length,2);
export const updates=new Map(prior);updates.set(app,base.replace(before,()=>after));
const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:existsSync(file)?hash(readFileSync(file,"utf8")):null,after:hash(text),bytes:Buffer.byteLength(text)}));
if(import.meta.main)await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),scope:"ifc-focused-draft-replacement",updates,plan,planFile:"ifc-standalone-r999997-plan.json"});
