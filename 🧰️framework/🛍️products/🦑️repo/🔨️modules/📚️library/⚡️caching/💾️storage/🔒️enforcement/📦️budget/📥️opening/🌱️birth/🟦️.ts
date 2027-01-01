import {lstatSync,mkdirSync,readdirSync,rmdirSync} from "node:fs";
import {dirname,join} from "node:path";
import {openNativePlatformStorageV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {partitionUseV1,type PartitionUseV1} from "../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🔎️holders/🟨️.mjs";
import {formatStampLanguagesV1} from "../../../../../../🏗️build/🧷️format-stamps/🟨️.mjs";
import policy from "../../🔣️policy.json" with {type:"json"};
import {repositoryPartitionBaseDirectoryV1,repositoryPartitionCapacityV1} from "../../🟦️.ts";
import {openRepositoryCachePartitionV1} from "../♻️reset/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const rule=schema.definitions.Policy.const,texts=schema.definitions.Texts.const,gib=1073741824;
/** 🌱️ The partitions this birth serves. */
export type FolderPartitionIdV1="rust";
/** ⚖️ Why a birth is refused, or `born`. */
export type FolderBirthVerdictV1="born"|"capacity"|"receipt"|"content"|"in-use"|"unknown";
/** 🔎️ What a birth decides on: `entries` and `mounted` list the partition and its folder `m`, `null` where the folder is missing. */
export type FolderBirthFactsV1=Readonly<{capacityBytes:number;declaredBytes:number;entries:readonly string[]|null;mounted:readonly string[]|null;use:PartitionUseV1["state"]}>;
/** 🌱️ The partition that was born. */
export type FolderBirthOutcomeV1=Readonly<{version:1;partition:FolderPartitionIdV1;directory:string;backing:"fixed.dir";capacityBytes:number}>;

/** 🗣️ One declared line in every selected language. */
export const folderBirthTextV1=(key:keyof typeof texts.en,values:Readonly<Record<string,string|number>>={},environment:Readonly<Record<string,string|undefined>>=process.env):string=>formatStampLanguagesV1(environment).map(language=>Object.entries(values).reduce((text,[name,value])=>text.replaceAll("{"+name+"}",String(value)),texts[language as keyof typeof texts][key] as string)).join("\n");

/** 🚫️ The refusal of a birth; nothing was created or moved. */
export class FolderBirthRefusedErrorV1 extends Error{readonly verdict:FolderBirthVerdictV1;constructor(verdict:Exclude<FolderBirthVerdictV1,"born">,message:string){super(message);this.name="FolderBirthRefusedErrorV1";this.verdict=verdict;}}

/** ⚖️ Whether a partition may be born as a folder. Pure and language-agnostic.
 * @see ./🧪️tests/🔣️.json
 * @see ./🧪️tests/🐍️.py */
export function folderBirthVerdictV1(facts:FolderBirthFactsV1):FolderBirthVerdictV1{
 if(!Number.isSafeInteger(facts.capacityBytes)||facts.capacityBytes%rule.alignBytes!==0||facts.capacityBytes<rule.minimumBytes||facts.capacityBytes>facts.declaredBytes)return "capacity";
 if(["image.json","fixed.dir","fixed.dmg"].some(name=>facts.entries?.includes(name)))return "receipt";
 if(facts.entries?.some(name=>name!==rule.emptyFolder)||facts.mounted?.length)return "content";
 return facts.use==="free"?"born":facts.use;
}

const listed=(directory:string):readonly string[]|null=>{const row=lstatSync(directory,{throwIfNoEntry:false});if(row===undefined)return null;return row.isDirectory()?readdirSync(directory):["not-a-folder"];};

/** 🐚️ Takes away the empty shell of a partition (`m`, then the folder itself), which a birth would otherwise set aside as `birth-<digest>`; `rmdir` refuses a folder that holds anything, so content that arrived meanwhile ends the birth. */
function removeEmptyShellV1(directory:string):void{for(const path of [join(directory,rule.emptyFolder),directory])try{rmdirSync(path);}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}}

/** 🌱️ Bears an empty partition as a plain folder whose receipt pins `capacityBytes`; it removes only the empty shell it finds, moves nothing and starts neither a graph nor a build.
 * @see ../♻️reset/🟦️.ts `openRepositoryCachePartitionV1`, which bears it with the smallest envelope when the host cannot spare an image */
export async function birthFolderPartitionV1(workspace:string,partition:FolderPartitionIdV1,capacityBytes:number,control:ResourceLeaseControl,useOf:typeof partitionUseV1=partitionUseV1):Promise<FolderBirthOutcomeV1>{
 checkResourceLeaseControl(control);
 const directory=repositoryPartitionBaseDirectoryV1(workspace,partition),declaredBytes=policy.partitions[partition].capacityBytes;
 const judge=()=>{
  const entries=listed(directory),mounted=listed(join(directory,rule.emptyFolder)),before=folderBirthVerdictV1({capacityBytes,declaredBytes,entries,mounted,use:"free"}),use=before==="born"&&entries!==null?useOf({paths:[directory]}):{state:"free" as const},verdict=folderBirthVerdictV1({capacityBytes,declaredBytes,entries,mounted,use:use.state});
  if(verdict==="born")return;
  const detail=verdict==="in-use"&&"holders" in use?use.holders.slice(0,4).map(row=>`${row.by} ${row.path}${row.pid===undefined?"":" "+row.pid}`).join(", "):verdict==="unknown"&&"reason" in use?use.reason:[...entries??[],...(mounted??[]).map(name=>rule.emptyFolder+"/"+name)].slice(0,6).join(", ");
  throw new FolderBirthRefusedErrorV1(verdict,folderBirthTextV1(verdict,{partition,detail,capacity:capacityBytes/gib,minimum:rule.minimumBytes/gib,maximum:declaredBytes/gib}));
 };
 judge();
 const leases=await openRepositoryCachePartitionV1(workspace,"leases",control);
 try{
  await leases.recheck();const leaseDirectory=repositoryLeaseDirectoryV1(workspace);mkdirSync(leaseDirectory,{recursive:true});mkdirSync(dirname(directory),{recursive:true});
  judge();checkResourceLeaseControl(control);removeEmptyShellV1(directory);
  const image=await openNativePlatformStorageV1({directory,leaseDirectory,filesystemBytes:capacityBytes-1048576,maximumPhysicalBytes:capacityBytes,control},{platform:process.platform,backend:"directory-partition"});
  await image.close();
 }finally{await leases.close();}
 if(repositoryPartitionCapacityV1(workspace,partition)!==capacityBytes)throw Error("Born folder partition must pin its stated capacity");
 return Object.freeze({version:1 as const,partition,directory,backing:"fixed.dir" as const,capacityBytes});
}
