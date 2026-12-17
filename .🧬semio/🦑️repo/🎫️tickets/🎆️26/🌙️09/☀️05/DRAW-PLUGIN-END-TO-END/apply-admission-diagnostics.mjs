import {dirname,join} from "node:path";import {fileURLToPath} from "node:url";import {strict as assert} from "node:assert";
const ticket=dirname(fileURLToPath(import.meta.url)),log=join(ticket,"🗑️generated/performance-dec10/draw-native-component-build-paged-canvas-retry.log");
const lines=(await Bun.file(log).text()).trim().split("\n"),latest=lines.filter(x=>x.includes('"resource":"cargo:')).at(-1);assert.ok(latest?.includes("cargo:workspace-selection"),"build no longer in workspace selection");
const changes=[];
for(const name of ["worker-admission-phase-witness.guarded.patch","replacement-wait-trace.guarded.patch"]){let rows=(await Bun.file(join(ticket,name)).text()).split("\n"),file;
for(let i=0;i<rows.length;i++){if(rows[i].startsWith("*** Update File: ")){file=rows[i].slice(17);continue}if(rows[i]!=="@@")continue;let before=[],after=[];while(++i<rows.length&&!rows[i].startsWith("@@")&&!rows[i].startsWith("*** ")){let r=rows[i];if(!r)continue;if(r[0]!="+")before.push(r.slice(1));if(r[0]!="-")after.push(r.slice(1))}i--;changes.push([file,before.join("\n"),after.join("\n")]);}}
for(const [file,before,after] of changes){const source=await Bun.file(file).text();assert.equal(source.split(before).length,2,"source changed: "+file);await Bun.write(file,source.replace(before,after));console.log("applied "+file)}
