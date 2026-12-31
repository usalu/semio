import {existsSync,readFileSync} from "node:fs";
const d=process.argv[2]!;
for(let i=0;i<3000;i++){readFileSync(`${d}/${i}`);existsSync(`${d}/gone-${i}`);}
