import { readdirSync, lstatSync, realpathSync, statfsSync } from "node:fs";
import { join, resolve } from "node:path";
const base = resolve("C:/t");
const allowed = ["bulk", "bulkchk", "bulkexe", "pcache", "re", "reb", "replace", "wdb"];
const cutoff = Date.parse("2026-12-02T00:00:00Z");
const same = (left:string,right:string) => resolve(left).toLowerCase() === resolve(right).toLowerCase();
for (const name of allowed) {
  const root=join(base,name);
  if (!same(realpathSync(root),root) || lstatSync(root).isSymbolicLink()) continue;
  const samples = [];
  let bytes=0, files=0, latest=0, skipped=0;
  const collect = (directory: string) => {
    for (const entry of readdirSync(directory,{withFileTypes:true})) {
      const file=join(directory,entry.name);
      if (entry.isSymbolicLink()) { skipped++; continue; }
      if (entry.isDirectory()) { collect(file); continue; }
      if (!entry.isFile() || !/\.(?:rlib|rmeta|pdb|lib)$/u.test(entry.name)) continue;
      const stat=lstatSync(file);
      if (stat.nlink!==1 || stat.mtimeMs>=cutoff) continue;
      bytes+=stat.size;
      files++;
      latest=Math.max(latest,stat.mtimeMs);
      if (stat.size>64*1024**2) samples.push({file,bytes:stat.size});
    }
  };
  collect(root);
  console.log(JSON.stringify({root, files, bytes, latest:latest?new Date(latest).toISOString():null, skipped, profileDirs:readdirSync(root,{withFileTypes:true}).filter(x=>x.isDirectory()).map(x=>x.name), largest:samples.sort((a,b)=>b.bytes-a.bytes).slice(0,3)}));
}
const stat=statfsSync(base);console.log(JSON.stringify({free:stat.bsize*stat.bavail}));
