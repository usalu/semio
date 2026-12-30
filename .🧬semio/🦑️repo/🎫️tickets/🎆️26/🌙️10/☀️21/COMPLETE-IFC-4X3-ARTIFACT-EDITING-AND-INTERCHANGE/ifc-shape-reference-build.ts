import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {sourceFile,preimage,shapeReference} from "./ifc-shape-reference-overlay.ts";
const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),output=process.argv[2],kind=process.argv[3];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));assert.ok(kind==="baseline"||kind==="candidate");
const source=readFileSync(sourceFile,"utf8");assert.equal(createHash("sha256").update(source).digest("hex"),preimage);const contents=shapeReference(source),build=Bun.build.bind(Bun);if(kind==="candidate")Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"shape-reference",setup(b){b.onLoad({filter:/native-shape[.]ts$/},({path})=>resolve(path)===sourceFile?{contents,loader:"ts"}:undefined)}}]});
try{await import(pathToFileURL(join(prototype,"build.ts")).href)}finally{Bun.build=build}
