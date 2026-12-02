import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import cachePolicy from"../../../⚡️caching/🔣️policy.json"with{type:"json"};
import neverInputSchema from"../../🕸️graph/🧭️roster/🧬️schema/🔣️.json"with{type:"json"};

const never=neverInputSchema.$defs.NeverInput.const,neverNames=new Set(never.directoryNames),neverDirectory=name=>neverNames.has(name)||never.directoryPrefixes.some(prefix=>name.startsWith(prefix)),neverFile=name=>never.fileInfixes.some(infix=>name.endsWith(infix)||name.includes(infix+".")),rules=schema.$defs.rules.const,generated=new Set(cachePolicy[rules.generatedDirectories.field]),noise=new Set(rules.machineLocalFileNames),suffixes=rules.machineLocalFileSuffixes,local=new Set(rules.machineLocalDirectoryNames),pathKinds=new Set(rules.machineLocalPathKinds),directoryKinds=new Set(rules.machineLocalDirectoryKinds);

/** 🧿️ The entries of a directory listing that belong to the source tree as the build sees it: operating-system noise never, a generated directory (the cache policy list) or a machine-local one (`machineLocalDirectoryNames`: git ignores it, a generator fills it on the machines that ran it) never where `isDirectory` says the entry is a directory or a link, a hollow directory (`isHollow`: nothing a repository can hold lies below it, so it is what a removed file leaves behind on one replica and never on another) never, everything else always. https://git-scm.com/docs/gitignore
 * @template T
 * @param {readonly T[]} entries
 * @param {(entry:T)=>string} nameOf
 * @param {(entry:T)=>boolean} isDirectory
 * @param {(entry:T)=>boolean} [isHollow]
 * @returns {T[]}
 * @see ./🧪️tests/🕳️hollow/🟦️.ts */
export function sourceTreeFilterV1(entries,nameOf,isDirectory,isHollow){
 return entries.filter(entry=>{const name=nameOf(entry);return!noise.has(name)&&!suffixes.some(suffix=>name.endsWith(suffix))&&!neverFile(name)&&!((generated.has(name)||local.has(name)||neverDirectory(name))&&isDirectory(entry))&&!(isHollow!==undefined&&isHollow(entry));});
}

/** 🕳️ Whether a directory holds no source file anywhere below it: every entry it lists is noise, generated output or a directory that is hollow itself (a link, a file and any entry that cannot be read count as source, so a doubt keeps the entry). `entriesOf(path)` lists a directory with its types; `depth` bounds the walk (a deeper tree is not hollow).
 * @see ./🧪️tests/🕳️hollow/🟦️.ts */
export function hollowDirectoryV1(path,entriesOf,join,depth=32){
 if(depth<=0)return false;
 let entries;try{entries=entriesOf(path);}catch{return false;}
 for(const entry of entries){
  const name=String(entry.name),isDirectory=entry.isDirectory()||entry.isSymbolicLink();
  if(sourceTreeFilterV1([entry],()=>name,()=>isDirectory).length===0)continue;
  if(!entry.isDirectory()||!hollowDirectoryV1(join(path,name),entriesOf,join,depth-1))return false;
 }
 return true;
}

/** 🧠️ The verdicts of {@link isMachineLocalPathV1} by directory, cleared whole at this many entries: the verification of a stored record asks the same few thousand paths for every row of every owner (600 owners of a slice, millions of calls), and a verdict depends on the directory components alone (every component counts for a directory, every component but the last for a file), so a file is answered by its directory and the memo holds one text per directory instead of one per file (65 thousand paths of 150 characters, about 25 MB, after one owner). */
const MACHINE_LOCAL_MEMO_ROWS=16384,machineLocalDirectoryMemo=new Map();

/** 🤖️ Whether a path lies below a machine-local directory (`machineLocalDirectoryNames`: git ignores it, a generator fills it on the machines that ran it), so that whatever the filesystem says about it names the machine and not the project; any directory component counts, in either spelling of the separator. The last component counts only for `directory` (the path is read as a directory: a file of that name is source, as in a listing).
 * @see ./🧪️tests/🤖️machine-local-paths/🟦️.ts */
export function isMachineLocalPathV1(path,directory=false){
 if(typeof path!=="string")return false;
 let place=path;
 if(!directory){const cut=Math.max(path.lastIndexOf("/"),path.lastIndexOf("\\"));if(cut<0)return false;place=path.slice(0,cut);}
 const known=machineLocalDirectoryMemo.get(place);
 if(known!==undefined)return known;
 const parts=place.split(/[\\/]/u);
 let found=false;
 const last=parts.length;
 for(let at=0;at<last&&!found;at++)found=local.has(parts[at]);
 for(let at=0;at+never.ticketPath.length<=last&&!found;at++)found=never.ticketPath.every((name,offset)=>parts[at+offset]===name);
 if(machineLocalDirectoryMemo.size>=MACHINE_LOCAL_MEMO_ROWS)machineLocalDirectoryMemo.clear();
 machineLocalDirectoryMemo.set(place,found);
 return found;
}

/** 🤖️ Whether an observation row (its kind and its path) is a fact of the filesystem about a machine-local path: the one predicate that recording and judging share for every kind (`machineLocalPathKinds`: `exists`, `stat`, `file`, `field`, `analysis`, the type, real-path and TypeScript probes, the listings), so a record made on a machine that ran the generators and one made on a machine that did not carry the same rows and every machine holds them; the kinds that read a directory (`machineLocalDirectoryKinds`) count the directory itself too. */
export function machineLocalRowV1(kind,path){return pathKinds.has(kind)&&isMachineLocalPathV1(path,directoryKinds.has(kind));}
