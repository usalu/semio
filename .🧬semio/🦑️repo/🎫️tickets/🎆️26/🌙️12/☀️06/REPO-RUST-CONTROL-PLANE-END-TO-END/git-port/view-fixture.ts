import {writeFileSync} from "node:fs";
import {parseGitViewV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/🟦️.ts";
const rec=(...rows:string[])=>rows.join("\0")+"\0";
const cases=[
 {id:"staged-deleted",porcelain:rec("AD added.txt","MD changed.txt"," M kept.txt"),extra:{deleted:["added.txt","changed.txt","Gone.txt"]}},
 {id:"plain",porcelain:rec("AD added.txt","MD changed.txt"," M kept.txt"),extra:{}},
 {id:"rename-skips-old-path",porcelain:rec("R  new.txt","old.txt","?? u.txt"," D d.txt"),extra:{}},
 {id:"copy-in-worktree-column",porcelain:rec(" C copy.txt","src.txt","M  s.txt"),extra:{}},
 {id:"ignored-and-short-records",porcelain:rec("!! ignored.log","??","xx","?? ok.txt","A  a.txt"),extra:{}},
 {id:"nfd-path-becomes-nfc",porcelain:rec("?? café.txt"," M café/x.txt"),extra:{untracked:["café.txt","composed́.txt"]}},
 {id:"refused-paths-leave-the-view",porcelain:rec("?? trailing./x.txt","?? dev/aux.txt","?? bad\\name.txt","?? ok/a.txt"," M tracked.txt"),extra:{}},
 {id:"untracked-extra-and-deleted-extra",porcelain:rec("?? a.txt","M  m.txt"),extra:{deleted:["m.txt","z.txt","z.txt"],untracked:["a.txt","b.txt"]}},
 {id:"empty",porcelain:"",extra:{}},
].map(row=>{const view=parseGitViewV1(row.porcelain,row.extra);return {...row,expect:{staged:view.staged,modified:view.modified,deleted:view.deleted,untracked:view.untracked,digest:view.digest,lines:view.lines,stage:view.stage}};});
writeFileSync(process.argv[2]!,JSON.stringify({version:1,cases},null,1)+"\n");
