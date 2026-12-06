const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers";
const {captureNxAuthorizerSourcesV1}=await import(process.cwd()+"/"+base+"/🟦️.ts");
for(const entry of ["📦️runtime/🟦️.ts","📜️script.ts"]){
 try{const source=await captureNxAuthorizerSourcesV1(process.cwd(),base+"/"+entry,AbortSignal.timeout(60000));console.log(entry,"ok",source.manifest.sources.length);}
 catch(error){console.log(entry,"failed",String(error));}
}
