import {readFileSync,existsSync} from "node:fs";
import {resolve,dirname,extname} from "node:path";
const root=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache"),uploader=resolve(root,"🛰️fleet/📤️uploader/🟦️.ts"),loaders={".ts":"ts",".mts":"ts",".cts":"ts",".tsx":"tsx",".js":"js",".mjs":"js",".cjs":"js",".jsx":"jsx"},literal=/(["'])(\.{1,2}\/[^"'\\\r\n]+\.(?:[cm]?[jt]sx?|json))\1/gu;
for(const mode of ["current","narrow"]){
 const files=new Map(),pending=[resolve(root,"📜️script.ts"),resolve(root,"🏁️entry.ts")],scanners=new Map();let total=0;
 while(pending.length){
  const path=pending.pop();if(files.has(path))continue;
  const data=readFileSync(path);let text=data.toString("utf8");
  if(mode==="narrow"&&path===uploader)text=text.replace('import("../../../../../🏗️build/🌡️host-capacity/🟦️.ts")','import("../../../../../🏗️build/🌡️host-capacity/🎛️control/🟦️.ts")');
  files.set(path,data.length);total+=data.length;const loader=loaders[extname(path)];if(!loader)continue;
  let scanner=scanners.get(loader);if(!scanner){scanner=new Bun.Transpiler({loader,target:"bun"});scanners.set(loader,scanner);}
  for(const record of scanner.scanImports(text.replace(/^#![^\r\n]*/u,"")))if(record.kind==="import-statement"&&(record.path.startsWith("./")||record.path.startsWith("../")))pending.push(resolve(dirname(path),record.path));
  for(const match of text.matchAll(literal)){const target=resolve(dirname(path),match[2]);if(!/\.d\.[cm]?ts$/u.test(target)&&!files.has(target)&&existsSync(target))pending.push(target);}
  if(files.size>15000)throw Error("census exceeded 15000 files");
 }
 console.log(JSON.stringify({mode,files:files.size,bytes:total}));
}
