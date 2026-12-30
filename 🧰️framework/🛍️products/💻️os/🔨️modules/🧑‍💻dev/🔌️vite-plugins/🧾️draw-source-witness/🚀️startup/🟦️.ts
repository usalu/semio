import {distributionPathOrder} from "../../../🚚️distribution/📥️source/🟦️.ts";

type Output=Readonly<{type:string;fileName:string;imports?:readonly string[];viteMetadata?:Readonly<{importedCss?:ReadonlySet<string>}>}>;
type Tag=Readonly<{name:string;attrs:Readonly<Record<string,string>>}>;

/** 🏷️ Reads start tags while skipping comments and HTML raw-text bodies. */
function tags(html:string):Tag[]{
 const result:Tag[]=[],lower=html.toLowerCase(),raw=new Set(["script","style","textarea","title","xmp","iframe","noembed","noframes"]);let at=0;
 while(at<html.length){
  const open=html.indexOf("<",at);if(open<0)break;
  if(html.startsWith("<!--",open)){const end=html.indexOf("-->",open+4);if(end<0)throw Error("Unclosed Draw HTML comment");at=end+3;continue;}
  if(html[open+1]==="!"||html[open+1]==="?"){const end=html.indexOf(">",open+2);if(end<0)throw Error("Unclosed Draw HTML declaration");at=end+1;continue;}
  const match=/^<([a-zA-Z][a-zA-Z0-9:-]*)/u.exec(html.slice(open));if(!match){at=open+1;continue;}
  const name=match[1]!.toLowerCase(),attrs:Record<string,string>=Object.create(null);let cursor=open+match[0].length,closed=false,self=false;
  while(cursor<html.length){
   while(/\s/u.test(html[cursor]??""))cursor++;
   if(html[cursor]===">"){cursor++;closed=true;break;}
   if(html[cursor]==="/"&&html[cursor+1]===">"){cursor+=2;closed=true;self=true;break;}
   const attribute=/^[^\s=/>]+/u.exec(html.slice(cursor));if(!attribute)throw Error("Invalid Draw HTML attribute");
   const key=attribute[0].toLowerCase();if(Object.hasOwn(attrs,key))throw Error("Duplicate Draw HTML attribute");cursor+=attribute[0].length;
   while(/\s/u.test(html[cursor]??""))cursor++;let value="";
   if(html[cursor]==="="){cursor++;while(/\s/u.test(html[cursor]??""))cursor++;const quote=html[cursor];
    if(quote==='"'||quote==="'"){const end=html.indexOf(quote,cursor+1);if(end<0)throw Error("Unclosed Draw HTML attribute");value=html.slice(cursor+1,end);cursor=end+1;}
    else{const match=/^[^\s>]+/u.exec(html.slice(cursor));if(!match)throw Error("Invalid Draw HTML value");value=match[0];cursor+=value.length;}
   }
   attrs[key]=value;
  }
  if(!closed)throw Error("Unclosed Draw HTML tag");result.push({name,attrs});
  if(raw.has(name)&&!self){const end=lower.indexOf("</"+name,cursor);if(end<0)throw Error("Unclosed Draw HTML raw text");const close=html.indexOf(">",end+name.length+2);if(close<0)throw Error("Unclosed Draw HTML raw text");cursor=close+1;}
  at=cursor;
 }
 return result;
}

/** 🧭️ Follows the exact HTML roots and Rollup static imports, excluding dynamic imports. */
export function deriveDrawStartupV1(html:string,bundle:Readonly<Record<string,Output>>):readonly string[]{
 const startup=new Set<string>(),pending=new Set<string>(),modules:string[]=[];
 const local=(url:string)=>{
  if(!url||/[\\:?#&\u0000-\u001f]/u.test(url)||url.startsWith("//"))throw Error("Unsupported Draw startup URL: "+url);
  let name:string;try{name=decodeURIComponent(url);}catch{throw Error("Invalid Draw startup URL: "+url);}
  if(/[\\:?#&%\u0000-\u001f]/u.test(name))throw Error("Unsupported Draw startup URL: "+url);
  if(name.startsWith("/"))name=name.slice(1);else if(name.startsWith("./"))name=name.slice(2);
  if(!name.startsWith("assets/")||name.split("/").some(part=>!part||part==="."||part===".."))throw Error("Escaping Draw startup URL: "+url);
  return name;
 };
 const output=(name:string,type:string)=>{const entry=bundle[name];if(!entry||entry.fileName!==name||entry.type!==type)throw Error("Missing Draw startup "+type+": "+name);return entry;};
 const style=(url:string)=>{const name=local(url);output(name,"asset");if(!name.endsWith(".css"))throw Error("Invalid Draw startup stylesheet: "+name);startup.add(name);};
 const module=(url:string)=>{const name=local(url);output(name,"chunk");if(!startup.has(name))pending.add(name);};
 for(const tag of tags(html)){
  if(tag.name==="base")throw Error("Draw startup HTML base is unsupported");
  if(tag.name==="script"){const type=(tag.attrs.type??"").toLowerCase(),src=tag.attrs.src;if(type==="module"){if(!src)throw Error("Inline Draw startup module is unsupported");modules.push(src);}else if(src)throw Error("Classic external Draw script is unsupported");}
  if(tag.name==="link"){const rel=(tag.attrs.rel??"").toLowerCase().split(/\s+/u);if(rel.includes("stylesheet")||(rel.includes("preload")&&(tag.attrs.as??"").toLowerCase()==="style")){if(!tag.attrs.href)throw Error("Missing Draw stylesheet URL");style(tag.attrs.href);}if(rel.includes("modulepreload")){if(!tag.attrs.href)throw Error("Missing Draw modulepreload URL");module(tag.attrs.href);}}
 }
 if(modules.length!==1)throw Error("Draw startup needs exactly one module entry");module(modules[0]!);
 while(pending.size){
  const name=pending.values().next().value!;pending.delete(name);if(startup.has(name))continue;const chunk=output(name,"chunk");startup.add(name);
  if(!Array.isArray(chunk.imports))throw Error("Missing Draw static import metadata: "+name);
  for(const dependency of chunk.imports){if(typeof dependency!=="string")throw Error("Invalid Draw static import");module(dependency);}
  const css=chunk.viteMetadata?.importedCss;if(css!==undefined){if(!(css instanceof Set))throw Error("Invalid Draw CSS metadata");for(const dependency of css){if(typeof dependency!=="string")throw Error("Invalid Draw CSS dependency");style(dependency);}}
  if(startup.size+pending.size>2048)throw Error("Draw startup asset limit exceeded");
 }
 return [...startup].sort(distributionPathOrder);
}
