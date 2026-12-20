const {remoteExecutionSidecarWatchV1}=await import(process.env.SIDECAR_MODULE!);
const role=(process.argv[2]??"scheduler") as never;
const watch=remoteExecutionSidecarWatchV1(role);
const c=watch.closure();
const root=process.cwd();
const files=[...c.files.keys()];
const own=files.filter(f=>f.includes("/🌐️remote-execution/")).length;
console.log(role,"files",files.length,"under remote-execution",own,"foreign",files.length-own);
const by=new Map<string,number>();
for(const f of files){const m=f.split("/🏗️build/")[1]??f;const k=m.split("/").slice(0,2).join("/");by.set(k,(by.get(k)??0)+1);}
console.log([...by].sort((a,b)=>b[1]-a[1]).slice(0,25).map(([k,n])=>`${n} ${k}`).join("\n"));
