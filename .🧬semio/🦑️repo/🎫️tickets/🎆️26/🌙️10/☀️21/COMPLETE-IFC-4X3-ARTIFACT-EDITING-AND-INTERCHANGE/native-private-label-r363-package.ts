/** 📦 Composes the held IFC2X3 label owner over the pinned R363 virtual source. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,dirname,relative} from "node:path";
import {updates as r363} from "./ifc-standalone-r363-portable";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command";
import {labelAppOverlayV1} from "./native-private-label-app-overlay";
import {labelPanelOverlayV1} from "./native-private-label-panel-overlay";
import {labelSessionOverlayV1} from "./native-private-label-session-overlay";
import {labelWorkerOverlayV1} from "./native-private-label-worker";
import {labelRetentionOverlayV1} from "./native-private-label-retention";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards"), prototype=resolve(root,"🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const app=resolve(prototype,"app.ts"),panel=resolve(prototype,"earlier-property-panel.ts"),session=resolve(prototype,"edition.ts"),worker=resolve(prototype,"edition-worker.ts"),owner=resolve(root,"🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts");
const sha=(s:string)=>createHash("sha256").update(s).digest("hex"),base=r363.get(app)!;
assert.equal(sha(base),"5f60816d8951c4a83e4297f72a02bf66e901ff34406b4509580a0d852682c985");
export const updates=new Map([[app,labelAppOverlayV1(base)],[panel,labelPanelOverlayV1(readFileSync(panel,"utf8"))],[session,labelSessionOverlayV1(readFileSync(session,"utf8"))],[worker,labelWorkerOverlayV1(readFileSync(worker,"utf8"))],[owner,labelRetentionOverlayV1(readFileSync(owner,"utf8"))]]);
const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:sha(readFileSync(file,"utf8")),after:sha(text),bytes:Buffer.byteLength(text)}));
if(import.meta.main)await standaloneReleaseCommand({app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),scope:"ifc-standalone-r363-held-label-candidate",updates,plan,planFile:"ifc-standalone-r999999-plan.json"});
