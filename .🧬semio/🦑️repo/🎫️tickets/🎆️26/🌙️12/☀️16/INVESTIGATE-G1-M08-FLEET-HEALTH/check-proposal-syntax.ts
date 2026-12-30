import {parse} from "@babel/parser";
const files=JSON.parse(await Bun.stdin.text()) as Record<string,string>;
for(const [path,source] of Object.entries(files)){parse(source,{sourceType:"module",plugins:["typescript","importAttributes"]});process.stdout.write(path+" parsed\n");}
