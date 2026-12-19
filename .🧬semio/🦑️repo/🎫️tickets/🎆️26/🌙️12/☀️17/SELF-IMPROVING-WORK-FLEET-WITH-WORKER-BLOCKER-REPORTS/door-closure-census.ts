import{existsSync,readFileSync,lstatSync}from"node:fs";
import{dirname,join,relative}from"node:path";
import{censusNxAuthorizerSourcesV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
const root=process.cwd(),entry=process.argv[2]!;
const census=await censusNxAuthorizerSourcesV1(root,entry,AbortSignal.timeout(240000),{installed:true});
const rows=census.sources.map(row=>({path:row.path,size:lstatSync(join(root,row.path)).size})).sort((a,b)=>b.size-a.size);
console.log("files",census.files,"bytes",census.sourceBytes);
for(const row of rows.slice(0,25))console.log(String(row.size).padStart(9),row.path);
const groups=new Map<string,number>();
for(const row of rows){const key=row.path.split("/").slice(0,Number(process.argv[3]??6)).join("/");groups.set(key,(groups.get(key)??0)+row.size);}
console.log("--- groups");
for(const[key,size]of[...groups].sort((a,b)=>b[1]-a[1]).slice(0,25))console.log(String(size).padStart(9),key);
