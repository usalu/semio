import {createHash} from "node:crypto";
import {dirname,relative,resolve,sep} from "node:path";
import {plugin} from "bun";
import {updates as ownerUpdates,virtual,digest as ownerDigest} from "./ifc-earlier-property-mutation-compose.ts";
import {path as app,source as appSource} from "./ifc-earlier-property-edit-app-shadow.ts";
import {source as panelSource} from "./ifc-earlier-property-edit-panel-shadow.ts";
if(ownerDigest!=="9bd09c697275660212b83c6817e739eadf0c7f79f4538768e1b6a8be137f888d")throw Error("mutation composition changed");
const panel=resolve(dirname(app),"earlier-property-panel.ts");
export const updates=new Map(ownerUpdates);updates.set(app,appSource);updates.set(panel,panelSource);
export const identity=[...updates].map(([file,text])=>({file:relative(process.cwd(),file).split(sep).join("/"),sha256:createHash("sha256").update(text).digest("hex")})).sort((a,b)=>a.file.localeCompare(b.file));
export const digest=createHash("sha256").update(JSON.stringify(identity)).digest("hex");
const escaped=[...updates.keys()].filter(file=>!virtual.has(file)).map(file=>Array.from(file,ch=>"\\^$.*+?()[]{}|".includes(ch)?String.fromCharCode(92)+ch:ch).join(""));
export function register():void {plugin({name:"property-edit-composed",setup(build){
 build.onResolve({filter:/(?:private_label|earlier_property_query|earlier-property-gate|earlier-property-panel)[.]ts$/},args=>{if(!args.importer||!args.path.startsWith("."))return;const file=resolve(dirname(args.importer),args.path);if(virtual.has(file))return {path:file,namespace:"property-virtual"};});
 build.onLoad({filter:/.*/,namespace:"property-virtual"},args=>({contents:updates.get(args.path)!,loader:"ts",resolveDir:dirname(args.path)}));
 build.onLoad({filter:new RegExp("^(?:"+escaped.join("|")+")$","u")},args=>({contents:updates.get(resolve(args.path))!,loader:"ts",resolveDir:dirname(args.path)}));
}});}
