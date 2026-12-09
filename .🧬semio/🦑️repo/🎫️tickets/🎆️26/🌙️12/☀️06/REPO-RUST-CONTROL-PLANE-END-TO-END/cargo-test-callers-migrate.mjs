import{readFileSync,writeFileSync}from"node:fs";
import{execFileSync}from"node:child_process";
import{relative,dirname,join}from"node:path";
const root=process.argv[2],mode=process.argv[3]??"list",only=process.argv[4];
const unused="🧪️testing/🦀️cargo/🟦️.ts",helper="🧪️testing/🦀️cargo/🛤️native/🟦️.ts";
const runs={runAdmittedCargoTestsV1:"runNativeCargoTestsV1",runAdmittedCargoLintV1:"runNativeCargoLintV1"};
const policies=["readCargoTestPolicyV1","admittedCargoTestPolicyV1"];
const files=execFileSync("git",["-c","core.quotepath=false","grep","-lE","runAdmittedCargo(Tests|Lint)V1","--","*.ts",":!*🎫️tickets*"],{cwd:root,encoding:"utf8",maxBuffer:1<<26}).split("\n").filter(Boolean);
function balanced(text,open){let depth=0,quote=null;for(let at=open;at<text.length;at++){const c=text[at];if(quote){if(c==="\\")at++;else if(c===quote)quote=null;continue;}if(c==='"'||c==="'"||c==="`"){quote=c;continue;}if("([{".includes(c))depth++;else if(")]}".includes(c)&&--depth===0)return at;}return -1;}
function split(text){const parts=[];let depth=0,quote=null,start=0;for(let at=0;at<text.length;at++){const c=text[at];if(quote){if(c==="\\")at++;else if(c===quote)quote=null;continue;}if(c==='"'||c==="'"||c==="`"){quote=c;continue;}if("([{".includes(c))depth++;else if(")]}".includes(c))depth--;else if(c===","&&depth===0){parts.push(text.slice(start,at));start=at+1;}}parts.push(text.slice(start));return parts;}
const uses=(text,name)=>(text.match(new RegExp("(?<![\\w$.])"+name.replace(/\$/g,"\\$")+"(?![\\w$])","g"))??[]).length;
function unusedRelativeImport(file){const target=join(root,"🧰️framework/🔨️modules/🏃️process",helper),path=relative(dirname(join(root,file)),target);return path.startsWith(".")?path:"./"+path;}
function transform(file){
 let text=readFileSync(join(root,file),"utf8");const flags=[],original=text;
 const importPattern=/import\s*(type\s+)?\{([^}]*)\}\s*from\s*"([^"]*🧪️testing\/🦀️cargo\/🟦️\.ts|@semio-tech\/process\/cargo-test)";?/g;
 const locals=new Map();let importMatch=null;
 for(const match of text.matchAll(importPattern)){if(match[1])continue;for(const spec of match[2].split(",").map(item=>item.trim()).filter(Boolean)){const [name,alias]=spec.split(/\s+as\s+/);if(runs[name])locals.set(alias??name,name);}importMatch=match;}
 if(!locals.size)return{file,changed:false,flags:["no facade import of the runners"]};
 const removed=new Set(),replacements=[];
 for(const [local,name] of locals){
  const call=new RegExp("(?<![\\w$.])"+local+"\\s*\\(","g");let match;
  while((match=call.exec(text))){const open=match.index+match[0].length-1,close=balanced(text,open);if(close<0){flags.push("unbalanced "+local);continue;}
   const args=split(text.slice(open+1,close));
   if(args.length!==5){flags.push(local+" with "+args.length+" arguments");continue;}
   if(/^[A-Za-z_$][\w$]*$/.test(args[1].trim())&&new RegExp("(?<![\\w$.])"+args[1].trim()+"\\.").test(args[0])){flags.push("request reads the TS policy "+args[1].trim());continue;}
   replacements.push({from:match.index,to:close+1,text:runs[name]+"("+args[0].trim()+")",policy:args[1].trim(),workspace:args[2].trim(),invocation:args[3].trim(),phase:args[4].trim()});}
 }
 if(flags.length)return{file,changed:false,flags};
 replacements.sort((a,b)=>b.from-a.from);
 for(const row of replacements)text=text.slice(0,row.from)+row.text+text.slice(row.to);
 const declaration=name=>new RegExp("[ \\t]*(?:const|let)\\s+"+name+"\\s*(?::[^=;]+)?=\\s*(?:await\\s+)?[^;\\n]*;[ \\t]*\\r?\\n?","g");
 for(const row of replacements)for(const identifier of [row.policy,row.phase])if(/^[A-Za-z_$][\w$]*$/.test(identifier)){const stripped=text.replace(declaration(identifier),"");if(uses(stripped,identifier)===0)text=stripped;}
 const needed=new Set([...locals.values()].map(name=>runs[name]));
 let first=true;
 text=text.replace(importPattern,(whole,type,list,path)=>{
  if(type)return whole;
  const kept=list.split(",").map(item=>item.trim()).filter(Boolean).filter(spec=>{const [name,alias]=spec.split(/\s+as\s+/),local=alias??name;return uses(text.replace(whole,""),local)>0;});
  if(first&&[...locals.keys()].some(()=>true)){first=false;for(const name of needed)if(!kept.includes(name))kept.push(name);}
  return kept.length?"import { "+kept.join(", ")+' } from "'+path+'";':"\u0000DROP\u0000";
 }).replace(/\u0000DROP\u0000\r?\n?/g,"");
 for(const name of ["createIssuedResourceControlV1","ScriptInvocation"]){
  text=text.replace(new RegExp("^import\\s*(?:type\\s*)?\\{\\s*"+name+"\\s*\\}\\s*from\\s*\"[^\"]*\";?[ \\t]*\\r?\\n","m"),whole=>uses(text.replace(whole,""),name)===0?"":whole);
 }
 return{file,changed:text!==original,text,flags,sites:replacements.length};
}
const results=files.filter(file=>!only||file.includes(only)).map(transform);
if(mode==="list"){for(const row of results)console.log((row.changed?"CHANGE ":"SKIP   ")+row.file+(row.flags.length?"  "+row.flags.join("; "):"")+(row.sites?"  sites="+row.sites:""));}
if(mode==="diff")for(const row of results)if(row.changed){const out=join(process.argv[5],row.file.replace(/\//g,"%"));writeFileSync(out,row.text);}
if(mode==="apply")for(const row of results)if(row.changed){writeFileSync(join(root,row.file),row.text);console.log("wrote "+row.file);}else console.log("kept  "+row.file+"  "+row.flags.join("; "));
