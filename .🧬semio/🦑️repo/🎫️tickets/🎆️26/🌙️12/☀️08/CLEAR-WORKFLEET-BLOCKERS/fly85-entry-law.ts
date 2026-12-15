import {readFileSync,readdirSync,statSync} from "node:fs";import {join,relative} from "node:path";
import {requireNxAuthorizerEntrySitesDeclaredV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
const root="/Users/ueli/Documents/semio",files=new Map<string,Uint8Array>();
const walk=(directory:string)=>{for(const name of readdirSync(directory)){if(name==="node_modules"||name===".git"||name===".cache"||name.startsWith("._"))continue;const path=join(directory,name),facts=statSync(path);if(facts.isDirectory())walk(path);else if(/\.[cm]?[jt]sx?$/u.test(name)&&!name.endsWith(".d.ts")&&!name.endsWith(".d.mts")&&!path.includes("/🧪️tests/")&&!path.includes("🧪️testing"))files.set(relative(root,path),readFileSync(path));}};
walk(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching"));
try{requireNxAuthorizerEntrySitesDeclaredV1(files,{SEMIO_LANGUAGE:"en"});console.log("entry sites ok",files.size);}catch(error){console.log("REFUSED",String((error as Error).message).slice(0,700));process.exit(1);}
