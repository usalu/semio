import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { dirname, join, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";

const scratch = join(import.meta.dirname,"🗑️generated");
const destination = resolve(process.argv[2]!);
assert.ok(destination.startsWith(scratch+sep));
const proto = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const owner = join(proto,"loader.ts");
const pending = join(scratch,"ifc-chosen-lang-loader.ts");
const digest = (text:string) => createHash("sha256").update(text).digest("hex");
const source = await readFile(pending,"utf8");
assert.equal(digest(await readFile(owner,"utf8")),"4d949148a8b09cb0995b533698febe5c5d5e013a2ef4c484f5dcf561a25e3069");
assert.equal(digest(source),"c917de4e841c82f50456bda06831a95ab4f108a8548da40192ad49c164e3ada9");
const build = Bun.build.bind(Bun);
Bun.build = options => build({...options,plugins:[...(options.plugins??[]),{name:"ifc-chosen-language",setup(builder){
 builder.onLoad({filter:/loader\.ts$/u},({path})=>resolve(path)===owner?{contents:source,loader:"ts",resolveDir:dirname(path)}:undefined);
}}]});
try { await import(pathToFileURL(join(proto,"build.ts")).href); } finally { Bun.build=build; }
