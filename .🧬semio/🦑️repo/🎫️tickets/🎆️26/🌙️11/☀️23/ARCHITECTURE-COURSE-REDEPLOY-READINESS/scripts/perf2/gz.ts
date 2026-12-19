import { gzipSync } from "node:zlib"; import { readdirSync, readFileSync } from "node:fs";
const d = process.argv[2] + "/assets";
for (const f of readdirSync(d).filter((n) => n.endsWith(".js") && n.startsWith("🌐️-"))) console.log(f, gzipSync(readFileSync(d + "/" + f)).length);
