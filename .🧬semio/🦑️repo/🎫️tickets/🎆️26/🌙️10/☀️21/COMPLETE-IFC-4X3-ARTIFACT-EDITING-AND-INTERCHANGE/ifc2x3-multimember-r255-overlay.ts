import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {plugin} from "bun";
import {multiMemberOwnerUpdates} from "./ifc2x3-multimember-owner-overlay.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),base=resolve(root,"🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),plannerPath=resolve(base,"earlier-fork-source-plan.ts"),editionPath=resolve(base,"edition.ts"),panelPath=resolve(base,"earlier-property-panel.ts");
const one=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("multi-member anchor "+a);return s.replace(a,()=>b)};
export function multiMemberUpdates(){
 const updates=multiMemberOwnerUpdates();let planner=readFileSync(plannerPath,"utf8"),edition=readFileSync(editionPath,"utf8"),panel=readFileSync(panelPath,"utf8");
 for(const [s,h]of [[planner,"f3714b2beaf9e804c1312102549f071f48cb01c63c677cf4a016e2a3a7a1a5f0"],[edition,"e6150ac16e9580feecfff8b50952ca091a849b40b017bb2829d13321a303f718"],[panel,"ee05c310b912d4f7cd91a038a10cdc8f3700fa74b9083e584fb5184fe355ef2b"]])if(createHash("sha256").update(s).digest("hex")!==h)throw Error("multi-member preimage");
 const start=planner.indexOf("export type ForkPlan="),end=planner.indexOf("async function statementEnd",start);if(start<0||end<0)throw Error("multi-member planner anchor");
 const helperStart=planner.indexOf("export async function planIdentifierForks(",end);if(helperStart<0)throw Error("multi-member planner function");
 const helper=planner.slice(end,helperStart);planner=planner.slice(0,start)+helper+readFileSync(resolve(import.meta.dirname,"ifc2x3-multimember-source-fragment.ts"),"utf8");
 edition=one(edition,'newProperty?:bigint;direction:"set"|"undo"|"redo";before:string;after:string;unchanged?:true','newProperty?:bigint;membersBefore:readonly bigint[];direction:"set"|"undo"|"redo";before:string;after:string;unchanged?:true');
 edition=one(edition,'change.direction!=="set"||typeof change.before!=="string"','change.direction!=="set"||!Array.isArray(change.membersBefore)||change.membersBefore.length<1||change.membersBefore.length>4096||change.membersBefore.some(id=>typeof id!=="bigint"||id<=0n||id>18446744073709551615n)||new Set(change.membersBefore).size!==change.membersBefore.length||!change.membersBefore.includes(edit.property)||typeof change.before!=="string"');
 panel=one(panel,"Only a shared Identifier in a set containing one property is eligible.","Only a shared Identifier in an exclusively occurrence-owned set of up to 4096 properties is eligible.");
 panel=one(panel,"Nur ein gemeinsam verwendeter Identifier in einem Satz mit einer Eigenschaft ist zulässig.","Nur ein gemeinsam verwendeter Identifier in einem ausschließlich dem Vorkommen gehörenden Satz mit bis zu 4096 Eigenschaften ist zulässig.");
 updates.set(plannerPath,planner);updates.set(editionPath,edition);updates.set(panelPath,panel);return updates;
}
export function register(){const updates=multiMemberUpdates();plugin({name:"multimember",setup(build){for(const [path,contents]of updates){const filter=new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");build.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(path)}))}}})}
