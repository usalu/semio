import{lstatSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{captureNxAuthorizerSourcesV1,nxAuthorizerCapturedImportsV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
const root=process.cwd(),entry=process.argv[2]!,out=process.argv[3]!;
const captured=await captureNxAuthorizerSourcesV1(root,entry,AbortSignal.timeout(280000),{installed:true}),imports=nxAuthorizerCapturedImportsV1(root,captured);
const size:Record<string,number>={},edges:Record<string,string[]>={};
for(const row of captured.manifest.sources)size[row.path]=lstatSync(join(root,row.path)).size;
for(const[path,map]of imports)edges[path]=Object.values(map).filter(t=>t in size);
writeFileSync(out,JSON.stringify({entry,size,edges}));
