import {isAbsolute,join,normalize,sep} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const P=schema.definitions.Protocol.const;

/** 🗂️ The directory a machine keeps its own state in when it declares one (`SEMIO_MACHINE_STATE_DIRECTORY`: an absolute path that stands for `<checkout>/.cache`), else `undefined`: the state stays in the checkout. A relative, empty or overlong declaration is no declaration. */
export function machineStateDirectoryV1(environment=process.env){
 const named=environment[P.environment];
 return named!==undefined&&named!==""&&isAbsolute(named)&&named.length<=P.maximumDirectoryCharacters?normalize(named):undefined;
}

/** 🧭️ `join(root,...segments)` with the machine state moved (a root inside the declared directory, such as a private test repository, or whose own `.cache` is the declared directory keeps its own state): a path below `<root>/.cache` (or `<root>/.nx`) goes below the declared state directory instead, every other path stays below the root. It is the only place that knows where a machine keeps what it writes; without a declaration it is exactly `join`. @see https://nodejs.org/api/path.html#pathjoinpaths */
export function machinePathV1(root,...segments){
 const parts=join(".",...segments).split(sep),relative=parts.join("/"),live=process.env[P.shared.liveRootEnvironment];
 const inScope=prefix=>relative===prefix||relative.startsWith(prefix+"/");
 if(live!==undefined&&isAbsolute(live)&&normalize(live)===live&&[...P.shared.prefixes,...P.checkoutIdentity].some(inScope))root=live;
 if(P.checkoutIdentity.some(inScope))return join(root,...segments);
 const directory=machineStateDirectoryV1();
 if(directory===undefined)return join(root,...segments);
 const base=directory.replace(/[\\/]+$/,""),own=normalize(root);
 if(own===base||base===join(own,".cache")||own.startsWith(base+sep))return join(root,...segments);
 const moved=P.moved.find(row=>row.prefix===parts[0]);
 return moved===undefined?join(root,...segments):join(directory,...moved.to,...parts.slice(1));
}
