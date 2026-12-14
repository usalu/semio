import {readRustSourceClosureV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {readFile} from "node:fs/promises";
const root=process.cwd(),entry="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🦀️.rs";
const rows=await readRustSourceClosureV1([entry],root,['unix','target_os="macos"','target_arch="aarch64"'],async path=>{try{return await readFile(path)}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error}}, {manifestDirectory:root,generated:()=>{}});
console.log(JSON.stringify({counts:rustSourceCountsV1(rows),sources:rows.filter(r=>r.kind==="source").map(({path,bytes})=>({path,bytes}))},null,2));
