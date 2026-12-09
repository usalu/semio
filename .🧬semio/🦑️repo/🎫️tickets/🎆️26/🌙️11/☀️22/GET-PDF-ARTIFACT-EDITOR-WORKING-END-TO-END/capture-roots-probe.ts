import {captureNxAuthorizerSourcesV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
const entry=process.argv[2]!;
const result=await captureNxAuthorizerSourcesV1(process.cwd(),entry,new AbortController().signal,{installed:true});
const paths=result.manifest.sources.map(row=>row.path);
console.log(JSON.stringify({files:paths.length,providers:paths.filter(path=>path.includes("providers/")||path.includes("/🔌️provider/"))},null,1));
