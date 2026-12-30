/** 🫱️ Which folders beside a checkout hold links of their own and how the folders of its packages are learned.
 * @see ./🧬️schema/🔣️.json */
export const dependencyConsumerHoldersV1=schema.$defs.Holders.const;

/** 🪝️ Names every generation that a link still leads into, read from the links themselves: in each consumer checkout and in everything materialized beside it (snapshot lanes, checkout copies, overlays), at the package folders that the recorded rows and the stamps of the lanes name; a link pins whether or not a record mentions it. `undefined` when a folder cannot be read, because then nothing is known to be unused.
 * @see ./🧪️tests/🐍️.py */
export function readDependencyLinkedKeysV1(storeRoot:string,consumers:readonly DependencyConsumerV1[],environment:Readonly<Record<string,string|undefined>>=process.env):readonly string[]|undefined{
 const rule=dependencyConsumerHoldersV1,generations=resolve(storeRoot,"j"),bases=[generations];try{bases.push(realpathSync(generations));}catch{}
 const keys=new Set<string>(),holders=new Set<string>(),folders=new Set<string>([""]),links=new Set<string>();
 const add=(folder:string):void=>{const parts=folder===""||folder==="."?[]:folder.split("/");for(let count=1;count<=parts.length;count++)folders.add(parts.slice(0,count).join("/"));};
 const list=(path:string):string[]=>{try{return readdirSync(path);}catch(error){if(absent(error))return [];throw error;}};
 const entries=(path:string):import("node:fs").Dirent[]=>{try{return readdirSync(path,{withFileTypes:true});}catch(error){if(absent(error))return [];throw error;}};
 const follow=(path:string):void=>{
  const written=readlinkSync(path),target=isAbsolute(written)?written:resolve(dirname(path),written);
  for(const base of bases)if(target.startsWith(base+sep)){const name=target.slice(base.length+1,base.length+1+dependencyConsumerProtocolV1.idUnits);if(KEY.test(name))keys.add(name);return;}
 };
 const linked=(path:string):boolean=>{
  try{
   if(!lstatSync(path).isSymbolicLink())return false;
   follow(path);
   return true;
  }catch(error){if(absent(error))return true;throw error;}
 };
 try{
  for(const consumer of consumers){
   holders.add(consumer.root);
   for(const row of consumer.rows)for(const link of row.links){links.add(link);add(link.split("/").slice(0,-1).join("/"));}
   const base=checkoutShortParentV1(consumer.root,environment);
   for(const name of list(base)){
    if(!rule.nested.includes(name)){holders.add(join(base,name));continue;}
    for(const child of list(join(base,name))){
     if(!child.endsWith(rule.stampSuffix)){holders.add(join(base,name,child));continue;}
     let offsets:unknown;try{offsets=(JSON.parse(readFileSync(join(base,name,child),"utf8")) as {offsets?:unknown}).offsets;}catch{}
     if(Array.isArray(offsets))for(const offset of offsets)if(typeof offset==="string")add(offset);
    }
   }
  }
  for(const holder of holders){
   for(const link of links)if(!link.endsWith("/"+rule.endpoint)&&link!==rule.endpoint)linked(join(holder,...link.split("/")));
   for(const folder of folders){
    const modules=join(holder,folder,rule.endpoint);
    if(linked(modules))continue;
    for(const entry of entries(modules)){
     const path=modules+sep+entry.name;
     if(entry.isSymbolicLink())follow(path);
     else if(entry.name.startsWith("@"))for(const child of entries(path))if(child.isSymbolicLink())follow(path+sep+child.name);
    }
   }
  }
 }catch{return undefined;}
 return Object.freeze([...keys].sort(compare));
}
