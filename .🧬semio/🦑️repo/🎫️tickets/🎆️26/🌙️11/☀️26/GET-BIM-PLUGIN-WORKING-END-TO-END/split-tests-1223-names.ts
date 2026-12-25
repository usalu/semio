import {selectRustSourceV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {rustTokens,rustTokenPairs,rustAttributes,rustVisibility,rustFindTopLevel,rustStringValue} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/📚️compiler/📖️syntax/🦀️rust/📦️packages/🟦️typescript/🟦️.ts";
import {readFileSync,existsSync,readdirSync} from "node:fs";
import {join,dirname,resolve,relative} from "node:path";
import {execFileSync} from "node:child_process";
const root=resolve(process.argv[2]!),bim=join(root,"✏️s/🔌️plugins/🏙️bim");
const walk=(d:string,out:string[])=>{for(const e of readdirSync(d,{withFileTypes:true})){const p=join(d,e.name);if(e.isDirectory()){if(e.name!=="target"&&e.name!=="node_modules")walk(p,out)}else if(e.name==="Cargo.toml")out.push(p)}return out};
const cfg0=execFileSync("rustc",["--print","cfg"]).toString().trim().split("\n").map(l=>l.replace(/="(.*)"$/,"=$1"));
for(const m of walk(bim,[]).sort()){
 const toml=Bun.TOML.parse(readFileSync(m,"utf8")) as any,name=toml.package?.name;if(!name)continue;
 const dir=dirname(m),entry=resolve(dir,toml.lib?.path??"src/lib.rs");if(!existsSync(entry))continue;
 const cfg=[...cfg0,"test",...Object.keys(toml.features??{}).map(f=>"feature="+f)];
 const file=(path:string,base:string,mods:string[])=>{
  const text=selectRustSourceV1(readFileSync(path,"utf8"),cfg,path),tokens=rustTokens(text),pairs=rustTokenPairs(tokens);
  const scope=(start:number,end:number,moduleBase:string,fileScope:boolean,mods:string[])=>{
   for(let i=start;i<end;){
    if(tokens[i]?.text==="#"&&tokens[i+1]?.text==="!"){i=pairs.get(i+2)!+1;continue}
    const attrs=rustAttributes(tokens,pairs,i,end),at=rustVisibility(tokens,pairs,attrs.next).next;
    const isTest=attrs.ranges.some(([a,b])=>{let j=a;while(j+1<b&&tokens[j+1]?.text==="::")j+=2;return["test","async_test"].includes(tokens[j]?.text??"")});
    if(tokens[at]?.text==="mod"&&tokens[at+1]?.kind==="identifier"){
     const n=tokens[at+1]!.text,boundary=at+2;
     const mount=attrs.ranges.filter(([a])=>tokens[a]?.text==="path").map(([a])=>rustStringValue(tokens[a+2])!)[0];
     if(tokens[boundary]?.text==="{"){const close=pairs.get(boundary)!;scope(boundary+1,close,resolve(moduleBase,mount??n),false,[...mods,n]);i=close+1;continue}
     const c=mount===undefined?[join(moduleBase,n+".rs"),join(moduleBase,n,"mod.rs")]:[resolve(fileScope?dirname(path):moduleBase,mount)];
     const child=c.find(existsSync)!;if(!child)throw Error("missing mod "+n+" in "+path);
     file(child,mount===undefined&&child.endsWith(n+".rs")?join(dirname(child),n):dirname(child),[...mods,n]);i=boundary+1;continue}
    let k=at;while(["async","unsafe","const","extern"].includes(tokens[k]?.text??""))k++;
    if(isTest&&tokens[k]?.text==="fn")console.log([name,[...mods,tokens[k+1]!.text].join("::"),relative(bim,path)].join("\t"));
    else if(isTest)console.error("test attr on non-fn",path,tokens[at]?.text,tokens[at+1]?.text);
    const boundary=rustFindTopLevel(tokens,pairs,at,end,new Set([";","{"]));if(boundary<0)break;i=(pairs.get(boundary)??boundary)+1}
  };
  scope(0,tokens.length,base,true,mods);
 };
 try{file(entry,dirname(entry),[])}catch(e){console.error(name,String((e as Error).message).slice(0,200))}
}
