import {lstatSync,readFileSync,readlinkSync,statSync} from "node:fs";
import {join} from "node:path";

const root=process.cwd();
for(const name of [".cache",".cache/b",".cache/b/d",".cache/b/l",".cache/b/n",".cache/b/t",".cache/b/g",".cache/b/x"]){const path=join(root,name);try{const row=lstatSync(path,{bigint:true});console.log(JSON.stringify({name,kind:row.isSymbolicLink()?"link":row.isDirectory()?"directory":"other",dev:String(row.dev),ino:String(row.ino),target:row.isSymbolicLink()?readlinkSync(path):undefined}));}catch(error){console.log(JSON.stringify({name,error:(error as NodeJS.ErrnoException).code}));}}
const log=join(process.env.HOME??"","Library/Caches/semio/host-capacity/warden/disk-watermark.reclaim.log");try{const row=statSync(log);if(row.size<=2097152){const lines=readFileSync(log,"utf8").split("\n").filter(line=>/^2026-12-17T10:(2[5-9]|3\d|4\d)/.test(line));console.log(JSON.stringify({log,lines:lines.slice(-45).map(line=>line.slice(0,350))}));}}catch{}
