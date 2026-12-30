import {readFileSync,readdirSync,realpathSync} from "node:fs";
import {dirname,join} from "node:path";
const root=process.cwd(),folder=process.argv[2]!;let same=0,bad=0;
for(const name of readdirSync(folder).filter(n=>n.endsWith(".patch"))){
 let file="",minus:string[]=[],plus:string[]=[];
 const spec=(l:string)=>[...l.matchAll(/(?:from |import\(|import )"([^"]+)"/g)].map(m=>m[1]!);
 const body=(l:string)=>l.slice(1).replace(/"[^"]*"/g,'""');
 const flush=()=>{if(minus.length!==plus.length){if(minus.length+plus.length){bad++;console.log("uneven",file.slice(-60),minus.length,plus.length);}}else minus.forEach((m,i)=>{const p=plus[i]!;if(body(m)!==body(p)){bad++;console.log("other change",file.slice(-60),m.slice(0,150),p.slice(0,150));}
  const a=spec(m),b=spec(p);a.forEach((s,k)=>{try{const x=realpathSync(Bun.resolveSync(s,dirname(join(root,file)))),y=realpathSync(join(root,dirname(file),b[k]!));if(x===y)same++;else{bad++;console.log("DIFFERENT",file.slice(-50),s,x.slice(-70),y.slice(-70));}}catch(e){bad++;console.log("unresolved",file.slice(-50),s,String(e).slice(0,120));}});});minus=[];plus=[];};
 for(const l of readFileSync(join(folder,name),"utf8").split("\n")){if(l.startsWith("--- "))continue;if(l.startsWith("+++ ")){flush();file=l.slice(6).replace(/\t.*/,"");}else if(l.startsWith("-")){if(plus.length)flush();minus.push(l);}else if(l.startsWith("+"))plus.push(l);else flush();}flush();}
console.log({same,bad});
