import {closeSync,openSync,readSync,readdirSync,statSync} from "node:fs";
import {join} from "node:path";

const root=process.cwd(),folders=[join(root,".cache/f/host-log"),join(root,".cache/f/ready"),join(process.env.HOME??"","Library/Caches/semio/host-capacity/warden")];
for(const folder of folders){
 let names:string[];try{names=readdirSync(folder).filter(name=>/\.log(?:\.\d+)?$/.test(name));}catch{continue;}
 for(const name of names){const file=join(folder,name);try{const stat=statSync(file);if(stat.mtimeMs<Date.parse("2026-12-17T10:20:00Z"))continue;const length=Math.min(stat.size,262144),data=Buffer.alloc(length),fd=openSync(file,"r");try{readSync(fd,data,0,length,stat.size-length);}finally{closeSync(fd);}const rows=data.toString("utf8").split("\n").filter(line=>/fixed\.dmg|image.*(?:retir|remov|detach|missing)|(?:retir|remov|detach).*image|cache.gc/i.test(line));if(rows.length)console.log(JSON.stringify({file,mtime:stat.mtime.toISOString(),matches:rows.length,tail:rows.slice(-3).map(line=>line.slice(0,500))}));}catch(error){console.log(JSON.stringify({file,error:(error as NodeJS.ErrnoException).code??"error"}));}}
}
