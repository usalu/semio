import {createHash} from "node:crypto";
import {readFileSync,existsSync} from "node:fs";
import {dirname,relative,resolve,sep} from "node:path";
import {plugin} from "bun";
import {updates as ownerUpdates,digest as ownerDigest} from "./ifc-earlier-private-scalar-transport-shadow.ts";
import {path as app,source as appSource} from "./ifc-earlier-scalar-app-shadow.ts";
import {path as panel,source as panelSource} from "./ifc-earlier-scalar-panel-shadow.ts";
import {path as draft,source as draftSource} from "./ifc-earlier-scalar-draft-shadow.ts";
if(ownerDigest!=="52e9dce987741af83a4bc2a26b1276bd365b2c9a26227e08758f20df3484549f")throw Error("scalar owner composition changed");
const ticket=resolve(import.meta.dirname,"ifc-earlier-property-scalar-ui.ts"),target=resolve(dirname(app),"earlier-property-scalar-ui.ts"),scalar=readFileSync(ticket,"utf8");
if(existsSync(target))throw Error("new scalar UI path exists");
const rewrite=(text:string)=>{const a=JSON.stringify(ticket);if(text.split(a).length!==2)throw Error("scalar UI import anchor");return text.replace(a,JSON.stringify("./earlier-property-scalar-ui.ts"));};
export const updates=new Map(ownerUpdates);updates.set(app,appSource);updates.set(panel,rewrite(panelSource));updates.set(draft,rewrite(draftSource));updates.set(target,scalar);
export const identity=[...updates].map(([file,text])=>({file:relative(process.cwd(),file).split(sep).join("/"),sha256:createHash("sha256").update(text).digest("hex")})).sort((a,b)=>a.file<b.file?-1:a.file>b.file?1:0);
export const digest=createHash("sha256").update(JSON.stringify(identity)).digest("hex");
export const virtual=new Set([target]);
const escaped=[...updates.keys()].filter(file=>!virtual.has(file)).map(file=>Array.from(file,ch=>"\\^$.*+?()[]{}|".includes(ch)?String.fromCharCode(92)+ch:ch).join(""));
export function register(){plugin({name:"scalar-composed",setup(build){
 build.onResolve({filter:/earlier-property-scalar-ui[.]ts$/},args=>{if(!args.importer||!args.path.startsWith("."))return;const file=resolve(dirname(args.importer),args.path);if(virtual.has(file))return {path:file,namespace:"scalar-virtual"};});
 build.onLoad({filter:/.*/,namespace:"scalar-virtual"},args=>({contents:updates.get(args.path)!,loader:"ts",resolveDir:dirname(args.path)}));
 build.onLoad({filter:new RegExp("^(?:"+escaped.join("|")+")$","u")},args=>({contents:updates.get(resolve(args.path))!,loader:"ts",resolveDir:dirname(args.path)}));
}});}
