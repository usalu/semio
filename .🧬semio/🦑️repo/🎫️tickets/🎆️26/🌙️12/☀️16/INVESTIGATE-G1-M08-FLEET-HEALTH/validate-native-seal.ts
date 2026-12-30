import Ajv from "ajv";
import {createHash} from "node:crypto";
import {readFileSync,createReadStream} from "node:fs";
import {join} from "node:path";
const root=process.cwd(),ticket=import.meta.dir;
const source=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🧬️schema/🔣️.json");
const schema=JSON.parse(readFileSync(source,"utf8"));
const directory="/Volumes/semio-store/v1/bootstrap/code/8c3af72fb2f5f6ef410463117b620f0206767c38b6978132433497c21094fdf6";
const seal=JSON.parse(readFileSync(join(directory,"sealed.json"),"utf8"));
const validator=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/SealedCode"});
const valid=validator(seal);
const row=seal.files.find((x:{path:string})=>x.path==="bin/repo-darwin-aarch64");
if(!row)throw Error("binary missing from seal");
const hash=createHash("sha256");let bytes=0;
for await(const chunk of createReadStream(join(directory,"files",...row.path.split("/")))){hash.update(chunk);bytes+=chunk.length;}
const actual=hash.digest("hex");
console.log(JSON.stringify({valid,errors:validator.errors,expected:row.sha256,actual,expectedBytes:row.bytes,bytes,matches:actual===row.sha256&&bytes===row.bytes}));
