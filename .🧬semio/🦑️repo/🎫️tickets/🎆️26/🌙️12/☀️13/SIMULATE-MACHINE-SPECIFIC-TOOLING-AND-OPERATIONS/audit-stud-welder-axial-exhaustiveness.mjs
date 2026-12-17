import {prefix} from "./check-stud-welder-axial-editor.mjs";
const base="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/",paths=new Set([...new Bun.Glob("**/*.rs").scanSync(base)].map(p=>base+p));for(const p of prefix.keys())if(p.startsWith(base)&&p.endsWith(".rs"))paths.add(p);
const rows=[];for(const p of paths){const s=prefix.get(p)??await Bun.file(p).text();if(typeof s!=="string"||!s.includes("ScrewGunDrive")||s.includes("StudWelderAxial"))continue;rows.push(p)}
console.log("Files mentioning Screw without Stud:");for(const p of rows)console.log(p);
await Bun.write(import.meta.dir+"/stud-welder-exhaustiveness-audit.md","# Stud Welder Exhaustiveness Audit\n\nThese files mention Screw but not Stud in the full staged overlay; each requires review because not every mention is an exhaustive variant match. This text search is not a Rust type check.\n\n"+rows.map(p=>"- "+p).join("\n")+"\n");
