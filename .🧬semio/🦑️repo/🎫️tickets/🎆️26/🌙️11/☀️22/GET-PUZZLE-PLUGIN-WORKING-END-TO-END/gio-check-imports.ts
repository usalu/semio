import {readdirSync,readFileSync,existsSync,statSync} from "node:fs";
import {join,dirname,resolve} from "node:path";
const roots=process.argv.slice(2);const files:string[]=[];
const walk=(d:string)=>{for(const e of readdirSync(d,{withFileTypes:true})){if(e.name==="node_modules"||e.name.startsWith("🗑"))continue;const p=join(d,e.name);if(e.isDirectory())walk(p);else if(/\.(ts|tsx)$/.test(e.name))files.push(p);}};
roots.forEach(walk);
const t=new Bun.Transpiler({loader:"ts"});
let bad=0;
for(const f of files){
 const src=readFileSync(f,"utf8");
 const re=/import\s+(?:type\s+)?\{([^}]*)\}\s*from\s*["'](\.[^"']*)["']/g;let m;
 while((m=re.exec(src))){
  const target=resolve(dirname(f),m[2]);if(!existsSync(target)||!statSync(target).isFile()){console.log("MISSINGFILE",f,m[2]);bad++;continue;}
  if(/^import\s+type/.test(m[0]))continue;
  let exp:string[];try{exp=t.scan(readFileSync(target,"utf8")).exports;}catch(e){continue;}
  const tsrc=readFileSync(target,"utf8");
  for(const n of m[1].split(",").map(s=>s.trim()).filter(Boolean)){if(n.startsWith("type "))continue;const name=n.split(/\s+as\s+/)[0].trim();if(!exp.includes(name)&&!new RegExp("export\\s+\\*|export\\s+(declare\\s+)?(type|interface|enum|const|class|function|async function)\\s+"+name+"\\b").test(tsrc)&&!new RegExp("\\b"+name+"\\b[^;]*\\}\\s*from").test(tsrc)){console.log("MISSING",f,name,"<-",m[2]);bad++;}}
 }
}
console.log("files",files.length,"bad",bad);
