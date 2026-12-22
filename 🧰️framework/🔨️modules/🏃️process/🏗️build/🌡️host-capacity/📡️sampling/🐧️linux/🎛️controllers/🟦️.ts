type Controller = "memory" | "cpu";
export type LinuxControllerV1 = Readonly<{version:1|2;root:string;mount:string;leaf:string}>;
type Resolution = LinuxControllerV1 | "absent" | "unavailable";

function membership(rows:string,controller:Controller):Readonly<{version:1|2;path:string}>|null{
 let unified:Readonly<{version:2;path:string}>|null=null;
 for(const row of rows.split(/\r?\n/u)){
  const separator=row.indexOf(":"),member=row.indexOf(":",separator+1);
  if(separator<0||member<0)continue;
  const id=row.slice(0,separator),controllers=row.slice(separator+1,member),path=row.slice(member+1);
  if(id==="0"&&controllers==="")unified={version:2,path};
  else if(controllers.split(",").includes(controller))return {version:1,path};
 }
 return unified;
}

const absolute=(path:string):boolean=>path==="/"||path.startsWith("/")&&path.slice(1).split("/").every(part=>part!==""&&part!=="."&&part!==".."&&!part.includes("\0"));
const escapes:Readonly<Record<string,string>>={"040":" ","011":"\t","012":"\n","134":"\\"};

function mountPath(field:string):string|null{
 const [first,...parts]=field.split("\\");
 let path=first!;
 for(const part of parts){
  const decoded=escapes[part.slice(0,3)];
  if(decoded===undefined)return null;
  path+=decoded+part.slice(3);
 }
 return absolute(path)?path:null;
}

const fields=(text:string):string[]=>text.split(/[\x09-\x0d\x20]+/u).filter(Boolean);

/** 🧭️ Resolves the mounted controller from the process's own mount namespace, preferring the widest visible ancestry. */
export function linuxControllerV1(members:string,mounts:string,controller:Controller):Resolution{
 const member=membership(members,controller);
 if(member===null)return "absent";
 if(!absolute(member.path))return "unavailable";
 let best:LinuxControllerV1|undefined;
 for(const row of mounts.split(/\r?\n/u)){
  const separator=row.indexOf(" - ");
  if(separator<0)continue;
  const [kind,,options]=fields(row.slice(separator+3));
  if(member.version===2?kind!=="cgroup2":kind!=="cgroup"||!options?.split(",").includes(controller))continue;
  const [,,,rawRoot,rawMount]=fields(row.slice(0,separator));
  if(rawRoot===undefined||rawMount===undefined)continue;
  const root=mountPath(rawRoot);
  if(root===null||best!==undefined&&root.length>=best.root.length)continue;
  const prefix=root==="/"?root:root+"/";
  if(member.path!==root&&!member.path.startsWith(prefix))continue;
  const mount=mountPath(rawMount);
  if(mount===null)continue;
  const suffix=member.path===root?"":member.path.slice(prefix.length);
  const leaf=suffix===""?mount:(mount==="/"?"":mount)+"/"+suffix;
  best={version:member.version,root,mount,leaf};
 }
 return best??"unavailable";
}

/** 🪜️ Lists the leaf and its visible ancestors through the selected mount, innermost first. */
export function linuxControllerDirectoriesV1(controller:LinuxControllerV1):readonly string[]{
 const prefix=controller.mount==="/"?"/":controller.mount+"/";
 if(controller.leaf!==controller.mount&&!controller.leaf.startsWith(prefix))throw Error("Invalid Linux controller ancestry");
 const directories=[controller.leaf];
 while(directories.at(-1)!==controller.mount){
  const dir=directories.at(-1)!;
  directories.push(dir.slice(0,dir.lastIndexOf("/"))||"/");
 }
 return directories;
}

export const linuxControllerFileV1=(dir:string,file:string):string=>(dir==="/"?"":dir)+"/"+file;

const MAX_KERNEL_UNSIGNED=2n**64n-1n;

/** 🔢️ Reads one unsigned Linux controller counter without exceeding its kernel width. */
export function linuxUnsignedV1(text:string):bigint|null{
 const value=text.trim();
 if(!/^[0-9]+$/u.test(value))return null;
 const digits=value.replace(/^0+(?=[0-9])/u,"");
 if(digits.length>20)return null;
 const parsed=BigInt(digits);
 return parsed<=MAX_KERNEL_UNSIGNED?parsed:null;
}

/** ⚙️ Reads a complete CFS quota or the controller's explicit unlimited sentinel. */
export function linuxCpuQuotaV1(version:1|2,quota:string|null,period:string|null):number|null|"unavailable"{
 if(quota===null)return "unavailable";
 const parts=version===2?fields(quota):[quota.trim(),period?.trim()];
 if(parts.length!==2||parts[0]===undefined||parts[1]===undefined)return "unavailable";
 const maximum=parts[0],cycle=linuxUnsignedV1(parts[1]);
 if(cycle===null||cycle===0n)return "unavailable";
 if(maximum===(version===2?"max":"-1"))return null;
 const allowance=linuxUnsignedV1(maximum);
 if(allowance===null||allowance===0n)return "unavailable";
 return Number((allowance+cycle-1n)/cycle);
}
