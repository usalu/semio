import assert from "node:assert/strict";
import {join,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {readFileSync} from "node:fs";
import {sourceFile,preimage,profileName} from "./ifc-profile-name-overlay.ts";
import {createHash} from "node:crypto";
const prototype=resolve(sourceFile,".."),original=readFileSync(sourceFile,"utf8");assert.equal(createHash("sha256").update(original).digest("hex"),preimage);const contents=profileName(original),output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));
const build=Bun.build.bind(Bun);Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"material-profile-name",setup(builder){builder.onLoad({filter:/material-inspector[.]ts$/},({path})=>resolve(path)===sourceFile?{contents,loader:"ts"}:undefined)}}]});
try{await import(pathToFileURL(join(prototype,"build.ts")).href)}finally{Bun.build=build}
