/** 🚪️ Runs the check of computed entry sites over the texts g1-m20 holds beyond the hub: bun m20-texts-pass-the-entry-check.ts <texts.json> from the root of a mirror. */
import {readFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
const {requireNxAuthorizerEntrySitesDeclaredV1}=await import(pathToFileURL(process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts").href);
const texts=Object.entries(JSON.parse(readFileSync(process.argv[2]!,"utf8")) as Record<string,string>).map(([path,text])=>[path,Buffer.from(text)] as const);
try{requireNxAuthorizerEntrySitesDeclaredV1(new Map(texts),{SEMIO_LANGUAGE:"en"});console.log("accepted",texts.length,"texts");}catch(error){console.log("refused",texts.length,"texts:",(error as Error).message.slice(0,600));process.exitCode=1;}
