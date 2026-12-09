/**
 * 🔤️ TS oracle of the literal Repo script command law: the arguments `literalRepoTaskArgumentsV1` reads from each command.
 * Usage: repo tools exec --light bun -- run-native-plan-literal-oracle.ts <output.json>
 */
import {resolve} from "node:path";
import {writeFileSync} from "node:fs";

const root=process.env.SEMIO_WORKSPACE_ROOT??resolve(import.meta.dir,"../".repeat(7));
const native=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🚀️exec/🪜️native-script/🟦️.ts"));
const commands=[
 "repo ./📜️script.ts generate","repo ./a.ts","repo ./a.mjs x y","repo ./a.js --flag=1 -- y","repo ./a.py","repo a.ts","repo ./a.ts $X","repo ./a.ts && b",
 "repo ./a b.ts","bun ./a.ts","repo ./.ts","repo ./a.tsx","repo ./a.ts  y","repo ./a.ts 'x'","repo ./a.ts \"x\"","repo ./dir/a.b.ts x*y","repo ./a.ts ~","repo ./a.ts #x",
 "repo ./a.ts x y","repo ./a.ts x\u0085y","repo ./a.ts x﻿y","repo ./a.ts x\u0080y","repo ./a.ts x\u007fy","repo ./a.ts x\ty","repo ./a.ts\n","repo ./a.ts (x)","repo ./a.ts [x]","repo ./a.ts {x}",
 "repo ./a.ts x\\y","repo ./a.ts x`y","repo ./a.ts x|y","repo ./a.ts x;y","repo ./a.ts x<y","repo ./a.ts x>y","repo ./a.ts !","repo ./a.ts ?","repo ./ü/ä.ts ö","repo ./a.ts ","repo ./a.ts"+" x".repeat(2040),"repo ./"+"a".repeat(4100)+".ts","",
];
writeFileSync(process.argv[2]!,JSON.stringify(commands.map(command=>({command,arguments:native.literalRepoTaskArgumentsV1(command)??null})),null,1)+"\n");
