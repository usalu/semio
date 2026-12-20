import {mkdir,readFile,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {pathToFileURL,fileURLToPath} from "node:url";
import assert from "node:assert/strict";
import Ajv from "ajv";
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧯️dependency-heal/";
const rows=JSON.parse(await readFile(base+"🧪️tests/locked-bootstrap.json","utf8"));
const validate=new Ajv({strict:false}).compile({type:"object",properties:{locked:{const:true},diagnostic:{type:"string",pattern:"Cannot find (?:module|package) [\'\"]@iarna/toml[\'\"]"}},required:["locked","diagnostic"]});
const {missingLockedBootstrapV1:check}=await import(pathToFileURL(resolve(base+"🟨️.mjs")).href);
const root=fileURLToPath(new URL("./🗑️generated/dependency-heal-oracle/",import.meta.url));await mkdir(root,{recursive:true});
for(const row of rows){if(row.lockMissing)await rm(join(root,"bun.lock"),{force:true});else await writeFile(join(root,"bun.lock"),row.locked?`    \"@iarna/toml\": [ \"@iarna/toml@2.2.5\"\n`:"");const expected=!!validate(row);assert.equal(check(root,row.diagnostic),expected,row.name);assert.equal(expected,Boolean(row.missing&&row.locked&&row.package==="@iarna/toml"),row.name);}
console.log(`dependency heal agrees with Ajv on ${rows.length} cases`);
