/** 🚦️ The switch of the service cases that load real LaunchAgents: off unless `SEMIO_REAL_LAUNCHD_TESTS` is `1`. Switched on, it first removes the probe jobs of runs whose process is gone; a run that is cut off leaves `KeepAlive` jobs behind.
 * @see ../🛠️service/🟦️.ts
 * @see ./🔣️.json */
export const LAUNCHD_PROBE_PREFIX_V1="tech.semio.e27probe.";
const SWITCH="SEMIO_REAL_LAUNCHD_TESTS";
const SKIPPED="real launchd cases skipped: they load real LaunchAgents, set SEMIO_REAL_LAUNCHD_TESTS=1 / echte launchd-Fälle übersprungen: sie laden echte LaunchAgents, SEMIO_REAL_LAUNCHD_TESTS=1 setzen";

export type RealLaunchdPortsV1=Readonly<{environment:Readonly<Record<string,string|undefined>>;platform:string;uid:number;own:number;alive:(pid:number)=>boolean;launchctl:(...args:string[])=>{status:number|null;stdout:string};say:(line:string)=>void}>;

/** 🫀️ Whether the process that started a probe job still lives; only the answer "no such process" counts as gone. */
export function probeOwnerAliveV1(pid:number):boolean{try{process.kill(pid,0);return true;}catch(error){return (error as {code?:string}).code!=="ESRCH";}}

/** 🧹️ The probe jobs of a `launchctl list` answer that belong to a process that is gone. */
export function leftoverProbesV1(listing:string,own:number,alive:(pid:number)=>boolean):string[]{
 return listing.split("\n").map(line=>line.split("\t").at(-1)!.trim()).filter(label=>{
  const owner=label.startsWith(LAUNCHD_PROBE_PREFIX_V1)?Number(label.slice(LAUNCHD_PROBE_PREFIX_V1.length).split(".")[0]):0;
  return Number.isInteger(owner)&&owner>1&&owner!==own&&!alive(owner);
 });
}

/** 🚦️ Whether the real cases run; without the switch it says so in one line and asks `launchctl` nothing. */
export function realLaunchdReadyV1(ports:RealLaunchdPortsV1):boolean{
 if(ports.platform!=="darwin")return false;
 if(ports.environment[SWITCH]!=="1"){ports.say(SKIPPED);return false;}
 if(ports.launchctl("print",`gui/${ports.uid}`).status!==0)return false;
 for(const label of leftoverProbesV1(ports.launchctl("list").stdout,ports.own,ports.alive))ports.launchctl("bootout",`gui/${ports.uid}/${label}`);
 return true;
}
