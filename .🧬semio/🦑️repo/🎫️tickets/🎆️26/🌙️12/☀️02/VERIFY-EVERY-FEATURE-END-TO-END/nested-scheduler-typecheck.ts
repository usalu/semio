import {writeFileSync} from "node:fs";
const stage = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/🗑️generated";
const input = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🗓️schedule/🟦️.ts";
const tool = Bun.spawn([process.execPath, "node_modules/typescript/bin/tsc", "--strict", "--noEmit", "--skipLibCheck", "--module", "esnext", "--moduleResolution", "bundler", "--target", "es2022", "--types", "bun", "--allowImportingTsExtensions", "--resolveJsonModule", input], {stdout:"pipe",stderr:"pipe"});
const [out,err,code] = await Promise.all([new Response(tool.stdout).text(),new Response(tool.stderr).text(),tool.exited]);
writeFileSync(stage+"/nested-scheduler-type-"+process.argv[2]+".log",out+err);
for (const line of (out+err).split("\n")) if (line.includes("reserveMegabytes") || line.includes(input)) console.log(line);
console.log("tsc status",code);
