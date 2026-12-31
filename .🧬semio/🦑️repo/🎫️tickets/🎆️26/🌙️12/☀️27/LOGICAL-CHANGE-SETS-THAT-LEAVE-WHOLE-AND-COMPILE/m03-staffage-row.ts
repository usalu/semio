/** 🧾️ The catalog rules `🩺️check --asset` leaves out: the manifest row of each named asset against its document and its style files. `bun m03-staffage-row.ts <catalog root> <asset id>...` */
import {join} from "node:path";
import {homedir} from "node:os";

const modules=join(homedir(),"Documents","semio","🎓️teaching","🏛️architecture","🧍️staffage","🔨️modules","🗂️catalog");
const{assetPathsFromFiles,availableStyles}=await import(join(modules,"📥️files","🟦️.ts"));
const{validateManifest}=await import(join(modules,"🟦️.ts"));
const[root,...ids]=process.argv.slice(2) as [string,...string[]];
const manifest=await Bun.file(join(root,"🔣️.json")).json(),paths=await assetPathsFromFiles(root);
let failed=0;
for(const id of ids){
 const found=paths.find((entry:{folder:string})=>entry.folder===id),row=manifest.entries.find((entry:{id:string})=>entry.id===id);
 const document=found===undefined?undefined:await Bun.file(found.path).json(),asset=document?.asset??document;
 const styles=found===undefined?[]:await availableStyles(found.categoryFolder,id,root);
 const at=`entries[${manifest.entries.indexOf(row)}]`;
 const issues=asset===undefined||row===undefined?[{code:"no-document-or-row",path:id}]:(validateManifest(manifest,[asset],new Map([[id,styles]])) as {code:string;path:string}[]).filter(issue=>issue.path===at||issue.path.startsWith(`${at}.`));
 failed+=issues.length?1:0;
 console.log(`${issues.length?"✗":"✓"} row ${id}${issues.map(issue=>`\n  ${issue.code} ${issue.path}`).join("")}`);
}
process.exit(failed?1:0);
