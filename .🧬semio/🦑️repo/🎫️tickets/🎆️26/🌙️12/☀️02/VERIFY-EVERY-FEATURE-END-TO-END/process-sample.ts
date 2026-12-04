const ps = `Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId,Name,CommandLine,ReadOperationCount,WriteOperationCount,OtherOperationCount,KernelModeTime,UserModeTime | ConvertTo-Json -Compress`;
const sample = () => JSON.parse(Bun.spawnSync(["powershell.exe","-NoProfile","-NonInteractive","-Command",ps],{stdout:"pipe",stderr:"pipe"}).stdout.toString());
const a=sample();
await Bun.sleep(10000);
const b=sample();
const root=a.find((p:any)=>p.CommandLine?.includes("components describe fem")&&p.CommandLine?.includes("script.ts"));
if(!root) throw new Error("managed owner not found");
const ids=new Set([root.ProcessId]);
for(let i=0;i<10;i++) for(const p of a) if(ids.has(p.ParentProcessId)) ids.add(p.ProcessId);
for(const p of a.filter((v:any)=>ids.has(v.ProcessId))) {const q=b.find((v:any)=>v.ProcessId===p.ProcessId);console.log(JSON.stringify({pid:p.ProcessId,parent:p.ParentProcessId,name:p.Name,alive:!!q,read:q&&q.ReadOperationCount-p.ReadOperationCount,write:q&&q.WriteOperationCount-p.WriteOperationCount,other:q&&q.OtherOperationCount-p.OtherOperationCount,cpuSeconds:q&&((q.UserModeTime-p.UserModeTime)+(q.KernelModeTime-p.KernelModeTime))/1e7}));}
