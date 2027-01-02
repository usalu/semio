import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.CandidateStorage.const;

/** 📁️ Projects the full receipt identity onto a bounded physical site cache path. */
export function siteCandidatePathV1(products:string,variant:string,receipt:string,files:readonly {path:string}[]){
 if(!/^[a-z0-9][a-z0-9-]*$/u.test(variant)||!/^[a-f0-9]{64}$/u.test(receipt))throw Error("Exact site candidate identity required");
 const directory=join(products,policy.root,variant,receipt),path=join(directory,policy.payload);
 for(const file of files)if(join(path,file.path).length>policy.maximumPathUnits)throw Error("Site candidate path exceeds the materialization limit: "+file.path);
 return {directory,path,payload:policy.payload};
}
