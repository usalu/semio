import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{readFileSync,readdirSync}from"node:fs";
import{join,relative,sep}from"node:path";
import{fileURLToPath}from"node:url";
import Ajv from"ajv";
import law from"./🔣️.json"with{type:"json"};
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{requireTestToolV1}from"../../../../../🧪️testing/🧰️toolchain/🟦️.ts";

/** 🧼️ Law: a test file of the native-build tree never reads the host. The admission tree has no exception: its tests take the process environment, the home and cache directories, the scratch root and the toolchain from the hermetic ports (`🧪️testing/🧰️toolchain/🧼️hermetic`), so a variable, a cache or an endpoint of the machine cannot change a result. The other native-build trees list what they still read in `🔣️.json`; the list only shrinks.
 * @see ../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts */
type Rule=Readonly<{id:string;scope:"code"|"text";pattern:string}>;

function mask(text:string,strings:boolean):string{
 const chars=[...text],length=chars.length;
 const blank=(from:number,to:number):void=>{for(let at=from;at<Math.min(to,length);at++)if(chars[at]!=="\n")chars[at]=" ";};
 const template=(start:number):number=>{
  let at=start;
  while(at<length){
   const char=chars[at]!;
   if(char==="\\"){if(strings)blank(at,at+2);at+=2;continue;}
   if(char==="`")return at+1;
   if(char==="$"&&chars[at+1]==="{"){
    let inner=at+2,depth=1;
    while(inner<length&&depth>0){
     const next=chars[inner]!;
     if(next==="{"){depth++;inner++;}
     else if(next==="}"){depth--;inner++;}
     else if(next==="`")inner=template(inner+1);
     else if(next==="'"||next==="\""){let end=inner+1;while(end<length&&chars[end]!==next){if(chars[end]==="\\")end++;end++;}if(strings)blank(inner,end+1);inner=end+1;}
     else inner++;
    }
    at=inner;continue;
   }
   if(strings)blank(at,at+1);
   at++;
  }
  return at;
 };
 let at=0;
 while(at<length){
  const char=chars[at]!,pair=char+(chars[at+1]??"");
  if(pair==="//"){let end=chars.indexOf("\n",at);if(end<0)end=length;blank(at,end);at=end;}
  else if(pair==="/*"){let end=at+2;while(end<length&&!(chars[end]==="*"&&chars[end+1]==="/"))end++;end=Math.min(length,end+2);blank(at,end);at=end;}
  else if(char==="'"||char==="\""){let end=at+1;while(end<length&&chars[end]!==char&&chars[end]!=="\n"){if(chars[end]==="\\")end++;end++;}if(strings)blank(at,end+1);at=end+1;}
  else if(char==="`")at=template(at+1);
  else at++;
 }
 return chars.join("");
}

const flagged=(text:string,rules:readonly Rule[]):string[]=>{
 const masked=new Map<boolean,string>();
 return rules.filter(rule=>{
  const pattern=new RegExp(rule.pattern,"u");if(!pattern.test(text))return false;
  const strings=rule.scope==="code";if(!masked.has(strings))masked.set(strings,mask(text,strings));
  return pattern.test(masked.get(strings)!);
 }).map(rule=>rule.id).sort();
};

const root=fileURLToPath(new URL("../../../",import.meta.url)),rules=law.rules as readonly Rule[];
const isTestFile=(path:string):boolean=>path.includes("/🧪️tests")||path.endsWith(".test.ts");
function testFiles(directory:string):string[]{
 return readdirSync(directory,{withFileTypes:true}).flatMap(entry=>{
  const path=join(directory,entry.name);
  if(entry.isDirectory())return entry.name==="node_modules"?[]:testFiles(path);
  return entry.name.endsWith(".ts")&&isTestFile("/"+relative(root,path).split(sep).join("/"))?[path]:[];
 });
}
const scanned=():Record<string,string[]>=>Object.fromEntries(testFiles(root).map(path=>[relative(root,path).split(sep).join("/"),flagged(readFileSync(path,"utf8"),rules)] as const).filter(([,found])=>found.length>0).sort(([left],[right])=>left<right?-1:1));

test("the law is closed by its schema",()=>{
 const ajv=new Ajv({strict:false});
 expect(ajv.validate(schema,law),JSON.stringify(ajv.errors)).toBe(true);
 expect(ajv.validate(schema,{...law,extra:1})).toBe(false);
 expect(ajv.validate(schema,{...law,residual:{"x.ts":["unknown"]}})).toBe(false);
});

test("the rules flag exactly what their vectors say",()=>{
 for(const vector of law.vectors)expect(flagged(vector.text,rules),vector.text).toEqual([...vector.flags].sort());
});

test("no test file of the admission tree reads the host, and no other native-build test file reads it beyond the list that only shrinks",()=>{
 const found=scanned(),admission=Object.keys(found).filter(path=>path.startsWith("🎟️admission/"));
 expect(admission,"admission tests use the hermetic ports").toEqual([]);
 const unlisted=Object.entries(found).filter(([path,ids])=>ids.some(id=>!(law.residual as Record<string,string[]>)[path]?.includes(id)));
 expect(unlisted,"a new host read: take it from the hermetic ports").toEqual([]);
 const stale=Object.entries(law.residual).filter(([path,ids])=>ids.some(id=>!found[path]?.includes(id)));
 expect(stale,"fixed already: remove it from the list").toEqual([]);
});

test("an independent Python scan finds the same files and rules",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),root,fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8",maxBuffer:64*1024*1024});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(scanned());
});
