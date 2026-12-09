/** 📦️ Lists every installed-package import in the sealed capture closure of entries, with the first importer chain, using the capture's own walker.
 * usage: bun self-heal-installed-census.ts <root> <entry>... */
import{captureNxAuthorizerSourcesV1,nxAuthorizerCapturedImportsV1}from"../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
export const installedImportsV1=async(root:string,entry:string)=>{
 const captured=await captureNxAuthorizerSourcesV1(root,entry,AbortSignal.timeout(300000),{installed:true}),map=nxAuthorizerCapturedImportsV1(root,captured),rows:{importer:string;specifier:string;target:string}[]=[];
 for(const[importer,imports]of map)for(const[specifier,target]of Object.entries(imports))if(target.startsWith("installed:"))rows.push({importer,specifier,target});
 return{entry,files:captured.manifest.sources.length,installed:rows};
};
if(import.meta.main){const[root,...entries]=process.argv.slice(2);for(const entry of entries)console.log(JSON.stringify(await installedImportsV1(root!,entry),null,1));}
