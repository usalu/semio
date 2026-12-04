import {censusNxAuthorizerSourcesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";

const root=process.cwd();
const entry=process.argv[2]??"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🔎️graph-query/🚪️current/🟦️.ts";
const census=await censusNxAuthorizerSourcesV1(root,entry,AbortSignal.timeout(30000),{installed:true});
console.log(JSON.stringify(census));
