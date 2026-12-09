import {readFileSync} from "node:fs";
const v=JSON.parse(readFileSync(process.argv[2]!,"utf8"));
for(const r of v.files)if(r.path===process.argv[3]){process.stdout.write(Buffer.from(r.base64,"base64"));process.exit(0);}
console.error("missing");
