/** 🧪 Compare affected directory and file plans with the repository selector and Ajv. */
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import Ajv from "ajv";

const root=process.cwd(),ticket=dirname(fileURLToPath(import.meta.url));
const build="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const owner=join(root,build,"🔬️test-file"),source=path=>pathToFileURL(join(owner,path)).href;
const {runTestFileCliV1}=await import(source("⌨️command/🟦️.ts"));
const schema=JSON.parse(readFileSync(join(owner,"🧬️schema/🔣️.json")));
const validate=new Ajv({strict:false}).compile({$ref:"#/definitions/Plan",definitions:schema.definitions});
const cases=JSON.parse(readFileSync(join(owner,"🎯️affected/🧪️tests/nested-suite.json")));
for(const lang of ["en","de"])for(const row of cases)for(const change of [join(row.directory,"🟦️.ts"),row.directory]){
 const file=join(row.directory,row.result);
 const tail=["--affected","--dry-run","--json","--lang="+lang,"--",change],lines=[],notices=[];
 const env={...process.env,SEMIO_LANGUAGE:lang,SEMIO_REPO_PROFILE:"1"};
 const code=await runTestFileCliV1(root,tail,env,line=>lines.push(line),{directory:root,notice:line=>notices.push(line),affected:{cacheDirectory:join(ticket,"🗑️generated/nested-suite-index")}});
 assert.equal(code,0);const plan=JSON.parse(lines.join("\n"));assert(validate(plan));assert.deepEqual(plan.files.map(row=>[row.file,row.suite]),[[file,row.suite]]);
 if(process.argv[2]==="--oracle"){console.log(lang,change,notices[0]);continue;}
 const native=spawnSync(resolve(process.argv[2]),["--repo",root,"test-file",...tail],{cwd:root,env,encoding:"utf8",timeout:12000});
 const served=native.stderr?.split("\n").some(line=>line.includes("\tcli.native.served\t")&&line.endsWith("\ttest-file"));
 assert(served,"affected nested suite did not return through Rust: "+(native.error?.code??native.status));assert.equal(native.status,0);
 assert.equal(native.stdout,lines.join("\n")+"\n");assert.deepEqual(native.stderr.split("\n").filter(line=>/^\[(?:affected|betroffen)\]/u.test(line)),notices);
 console.log(lang,change===row.directory?"directory":"file","matched");
}
