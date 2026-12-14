import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const root=process.cwd(),path="🧰️framework/🔨️modules/🛂️manifest/🧮️arg-schema/📝️staging/limits.rs",bytes=readFileSync(resolve(root,path));
if(createHash("sha256").update(bytes).digest("hex")!=="bdd11898df29279319a8607ad5654f5ecdefd025089474717e968ada96c61019")throw Error("live file changed");
const result=Bun.spawnSync(["repo","tools","exec","--light","rustup","--","run","nightly-2026-07-20","rustfmt","--edition","2021","--emit","stdout"],{cwd:root,stdin:new Blob([bytes]),stdout:"ignore",stderr:"pipe"});
if(result.exitCode!==0)throw Error(new TextDecoder().decode(result.stderr));console.log(JSON.stringify({path,parsed:true}));
