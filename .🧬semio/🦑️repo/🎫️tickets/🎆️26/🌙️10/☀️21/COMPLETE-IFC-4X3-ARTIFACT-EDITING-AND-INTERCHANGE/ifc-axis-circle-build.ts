import assert from "node:assert/strict";
import {join,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {readFileSync} from "node:fs";
import {axisFile,preimage,axisCircle} from "./ifc-axis-circle-overlay.ts";
import {createHash} from "node:crypto";
const prototype=resolve(axisFile,".."),original=readFileSync(axisFile,"utf8");assert.equal(createHash("sha256").update(original).digest("hex"),preimage);const contents=axisCircle(original),output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));
const build=Bun.build.bind(Bun);Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"axis-circle",setup(builder){builder.onLoad({filter:/axis-preview[.]ts$/},({path})=>resolve(path)===axisFile?{contents,loader:"ts"}:undefined)}}]});
try{await import(pathToFileURL(join(prototype,"build.ts")).href)}finally{Bun.build=build}
