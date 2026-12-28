import {realpathSync} from "node:fs";
import {basename,dirname,isAbsolute,join,normalize,sep} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const P=schema.definitions.Protocol.const;

/** 🗂️ The directory a machine keeps its own state in when it declares one (`SEMIO_MACHINE_STATE_DIRECTORY`: an absolute path that stands for `<checkout>/.cache`), else `undefined`: the state stays in the checkout. A relative, empty or overlong declaration is no declaration. */
export function machineStateDirectoryV1(environment=process.env){
 const named=environment[P.environment];
 return named!==undefined&&named!==""&&isAbsolute(named)&&named.length<=P.maximumDirectoryCharacters?normalize(named):undefined;
}

/** 🪪️ Whether `root` is exactly a root this process was started for (`shared.rootEnvironments`, or the snapshot its receipt lies beside, `shared.receipt`), by spelling or by its real place; `undefined` when the process names none. Only such a root shares the state of another tree: a folder below it, such as the temporary folder of a test, or beside it is a root of its own. @see ./🧬️schema/🔣️.json */
export function machineNamedRootV1(root,environment=process.env){
 const receipt=environment[P.shared.receipt.environment],named=[...P.shared.rootEnvironments.map(key=>environment[key]),receipt?.endsWith(P.shared.receipt.suffix)?receipt.slice(0,-P.shared.receipt.suffix.length):undefined].filter(value=>value!==undefined&&isAbsolute(value));
 if(named.length===0)return undefined;
 const physical=path=>{try{return realpathSync(path);}catch{const parent=dirname(path);return parent===path?path:join(physical(parent),basename(path));}},plain=path=>path.replace(/[\\/]+$/u,"");
 return named.some(value=>plain(normalize(value))===plain(normalize(root))||plain(physical(value))===plain(physical(root)));
}

/** 🗣️ Refuses a path of the machine-wide state when a run on a source snapshot names no root at all: neither the live state nor a private one would be known to be right, and two processes of one machine would hold their leases in different places. @see ./🧬️schema/🔣️.json */
function requireNamedRootV1(root,live,named){
 const plain=path=>normalize(path).replace(/[\\/]+$/u,"");
 if(named!==undefined||plain(root)===plain(live))return named===true;
 throw Object.assign(new Error(["en","de"].map(language=>schema.definitions.Texts.const[language].unnamed.replace("{live}",live).replace("{root}",root)).join(" / ")),{code:"snapshot-root-unnamed",root,live});
}

/** 🧭️ `join(root,...segments)` with the machine state moved (a root inside the declared directory, such as a private test repository, or whose own `.cache` is the declared directory keeps its own state; so does every root that is not exactly one this process names, when it names one, see {@link machineNamedRootV1}): a path below `<root>/.cache` (or `<root>/.nx`) goes below the declared state directory instead, every other path stays below the root. It is the only place that knows where a machine keeps what it writes; without a declaration it is exactly `join`. @see https://nodejs.org/api/path.html#pathjoinpaths */
export function machinePathV1(root,...segments){
 const parts=join(".",...segments).split(sep),relative=parts.join("/"),live=process.env[P.shared.liveRootEnvironment];
 const inScope=prefix=>relative===prefix||relative.startsWith(prefix+"/");
 if(live!==undefined&&isAbsolute(live)&&normalize(live)===live&&P.shared.prefixes.some(inScope)&&requireNamedRootV1(root,live,machineNamedRootV1(root)))root=live;
 const directory=machineStateDirectoryV1();
 if(directory===undefined||machineNamedRootV1(root)===false)return join(root,...segments);
 const base=directory.replace(/[\\/]+$/,""),own=normalize(root);
 if(own===base||base===join(own,".cache")||own.startsWith(base+sep))return join(root,...segments);
 const moved=P.moved.find(row=>row.prefix===parts[0]);
 return moved===undefined?join(root,...segments):join(directory,...moved.to,...parts.slice(1));
}
