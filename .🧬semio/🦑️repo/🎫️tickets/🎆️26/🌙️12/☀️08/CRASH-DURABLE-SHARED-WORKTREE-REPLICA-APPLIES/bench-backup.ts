import {copyFileSync,mkdirSync,readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {createHash} from "node:crypto";
import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {blobPathV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
const tables=tablesV1();await loadLocal(localPathsV1("C:/t/rpb/prev"),tables,"read");
const base="",paths=readFileSync("C:/t/rpb/touched3.txt","utf8").split("\n").filter(Boolean);
for(const rel of paths){const path=base+rel,e=tables.files.get(path)??tables.manifest.get(path);
 if(e?.sha256===undefined){console.log("none",rel);continue;}
 const now=createHash("sha256").update(readFileSync(join("C:/semio",path))).digest("hex");
 const out=join("C:/t/sync-backup-2026-12-11/agent3",rel.split("/").slice(-6).join("/"));mkdirSync(dirname(out),{recursive:true});
 try{copyFileSync(blobPathV1("S:\\",e.sha256),out);console.log(e.sha256===now?"same-as-current":"saved",rel);}catch(error){console.log("BLOB MISSING",rel,String(error).slice(0,60));}}
process.exit(0);
