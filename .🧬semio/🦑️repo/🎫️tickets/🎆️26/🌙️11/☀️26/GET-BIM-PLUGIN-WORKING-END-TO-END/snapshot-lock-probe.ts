import {requireJavascriptLocksInSyncV1,readJavascriptLockScopesV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🟦️.ts";
const root=process.argv[2]!;
console.log(readJavascriptLockScopesV1(root).map(s=>s.scope+":"+[...s.manifests.keys()].length));
try{requireJavascriptLocksInSyncV1(root,undefined,{SEMIO_LANGUAGE:"en"});console.log("IN SYNC");}catch(e){console.log("REFUSED",(e as Error).message.slice(0,400));}
