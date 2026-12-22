/** 🔭️ The supervisor side of the install-door oracle: reads the door files of the installation root `argv[2]`, samples the holder's tree twice `argv[3]` milliseconds apart with the real process table, and prints the custody verdict under the door numbers `argv[4]` (JSON).
 * @see ./🔬️oracle.py */
import{execFileSync}from"node:child_process";
import{readyInstallDoorCpuStepV1,readyInstallDoorCustodyV1,readyInstallDoorReadV1,readyInstallDoorTreeCpuV1,readyReadRowsV1,type ReadyInstallDoorCpuV1,type ReadyInstallDoorNumbersV1}from"../../🟦️.ts";

const [directory,window,numbers]=[process.argv[2]!,Number(process.argv[3]),JSON.parse(process.argv[4]!) as ReadyInstallDoorNumbersV1];
const sample=(prior:ReadyInstallDoorCpuV1|null):ReadyInstallDoorCpuV1|null=>{
 const holder=readyInstallDoorReadV1(directory).holder,rows=execFileSync("ps",["-A","-o","pid=,ppid=,rss=,time="],{encoding:"utf8",env:{...process.env,LC_ALL:"C"}}),cpuMs=holder===null?null:readyInstallDoorTreeCpuV1({pid:holder.pid,rows});
 return holder===null||cpuMs===null?prior:readyInstallDoorCpuStepV1(prior,{pid:holder.pid,cpuMs,nowMs:Date.now()},numbers);
};
const first=sample(null);
await new Promise(done=>setTimeout(done,window));
const cpu=sample(first),table=await readyReadRowsV1();
process.stdout.write(JSON.stringify(readyInstallDoorCustodyV1({waitedSeconds:10,files:readyInstallDoorReadV1(directory),table,cpu,nowMs:Date.now(),numbers}))+"\n");
