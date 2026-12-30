import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {strict as assert} from "node:assert";
import Parser from "web-tree-sitter";
const root=process.cwd(),here=import.meta.dir,patch=readFileSync(here+"/central-air-assembled-export.patch","utf8").split("\n");
const files=new Map<string,string>();let current="",kind="",hunk:string[]=[];
const apply=()=>{if(!hunk.length)return;const before=hunk.filter(x=>x[0]===" "||x[0]==="-").map(x=>x.slice(1)).join("\n")+"\n",after=hunk.filter(x=>x[0]===" "||x[0]==="+").map(x=>x.slice(1)).join("\n")+"\n",source=files.get(current)!;assert.equal(source.split(before).length-1,1,current+": non-unique or stale hunk");files.set(current,source.replace(before,after));hunk=[];};
for(const line of patch){if(line.startsWith("*** Update File: ")){apply();current=line.slice(17);kind="update";files.set(current,readFileSync(resolve(root,current),"utf8"));}else if(line.startsWith("*** Add File: ")){apply();current=line.slice(14);kind="add";files.set(current,"");}else if(line==="@@"){apply();}else if(line==="*** End Patch"){apply();}else if(kind==="add"&&line.startsWith("+")){files.set(current,files.get(current)!+line.slice(1)+"\n");}else if(kind==="update"&&/^[ +\-]/.test(line))hunk.push(line);}
assert.equal(files.size,5);await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for(const [file,text] of files)if(file.endsWith(".rs"))assert.equal(parser.parse(text).rootNode.hasError(),false,file);
const candidate=[...files].find(([name])=>name.endsWith("🧬️encoder/🌬️cav.rs"))![1];
assert.ok(candidate.includes("fn admit_cav(model: &Model)"));assert.ok(candidate.includes("cav.node-collision"));assert.ok(candidate.includes("cav.zone-owned"));assert.ok(candidate.includes("schedule_type_limits_name"));
console.log("PASS: five in-memory files, unique source anchors and Rust syntax; admission and ownership checks present");
