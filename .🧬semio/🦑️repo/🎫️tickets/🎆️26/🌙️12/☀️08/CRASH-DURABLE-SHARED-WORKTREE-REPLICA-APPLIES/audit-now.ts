import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {readFileSync,existsSync} from "node:fs";import {createHash} from "node:crypto";
const list:string[]=JSON.parse(readFileSync(process.argv[2],"utf8"));
const paths=localPathsV1("C:/semio"),tables=tablesV1();await loadLocal(paths,tables,"read");const {manifest,book,files,queue}=tables;
for(const p of list){const id=book.find(p);const h=id!==undefined&&manifest.live(id)?manifest.entryAt(id):undefined,r=id!==undefined&&files.live(id)?files.entryAt(id):undefined;
 const l=existsSync("C:/semio/"+p)?createHash("sha256").update(readFileSync("C:/semio/"+p)).digest("hex"):null;
 console.log(p.slice(-62).padEnd(62),"| head",h?.hlc?.slice(0,13),h?.hlc?.split("-").pop(),h?.sha256?.slice(0,6),"| row",r?.hlc?.slice(0,13),r?.sha256?.slice(0,6),"| local",l?.slice(0,6),"| local==head",l===h?.sha256,"local==row",l===r?.sha256,"queued",queue.hasId(id!));}
