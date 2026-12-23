import {spawn,spawnSync} from "node:child_process";
import {join,resolve} from "node:path";
/** 🧪️ Footprint of a bare bun process that only imports the named modules: `bun <this> <workspace> <module>...` (macOS, starts and ends its own processes only). */
const [rootArgument,...modules]=process.argv.slice(2),root=resolve(rootArgument!);
const BUILD="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
for(const name of modules){
 const file=name==="-"?"":join(root,name.startsWith("@")?join(BUILD,name.slice(1)):name);
 const code=(file?`await import(${JSON.stringify(file)});`:"")+`Bun.gc(true);const{heapStats}=await import("bun:jsc");console.log(JSON.stringify({heap:Math.round(heapStats().heapSize/1048576),rss:Math.round(process.memoryUsage().rss/1048576)}));setInterval(()=>{},1000)`;
 const child=spawn(process.execPath,["-e",code],{cwd:root,stdio:["ignore","pipe","inherit"]});
 const line=await new Promise<string>(done=>{child.stdout!.once("data",data=>done(String(data).trim()));child.once("exit",()=>done("{}"));});
 await Bun.sleep(300);
 const found=/Footprint:\s+([\d.]+)\s+(KB|MB|GB)/u.exec(spawnSync("footprint",[String(child.pid)],{encoding:"utf8"}).stdout??"");
 child.kill("SIGKILL");
 console.log(JSON.stringify({module:name,footprintMegabytes:found?Math.round(Number(found[1])*(found[2]==="GB"?1024:found[2]==="KB"?1/1024:1)):null,...JSON.parse(line)}));
}
