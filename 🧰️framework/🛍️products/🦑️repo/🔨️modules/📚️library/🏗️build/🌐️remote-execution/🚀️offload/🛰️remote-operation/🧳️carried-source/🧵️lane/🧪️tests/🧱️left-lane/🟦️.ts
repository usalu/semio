import{existsSync,mkdirSync,realpathSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{UNIT_CACHE_POLICY_V1}from"../../../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";
import{enterLaneV1}from"../../../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";

const{retention,layout}=UNIT_CACHE_POLICY_V1;
/** 🧱️ A lane as a finished Cargo run leaves it in the store `store`: its record, the shared ledger it named, one target binding and one receipt that only lies in the lane. `receipt` is where that receipt belongs afterwards. */
export function leftLaneV1(store:string,id:string){
 const units=join(store,"u"),shared=join(store,"b","p"),entered=enterLaneV1(units,id,undefined,["x"],"p"),{paths}=entered,target=realpathSync(paths.target).replaceAll("\\","/").normalize("NFC"),name=`cargo-unit-provenance-${id}.json`;
 writeFileSync(join(paths.target,layout.destination),JSON.stringify({version:1,targetDirectory:target,sharedBuild:shared})+"\n");
 writeFileSync(join(paths.target,".cargo-store.json"),JSON.stringify({version:1,buildDirectory:paths.build,targetDirectory:paths.target})+"\n");
 mkdirSync(join(paths.build,retention.ledger),{recursive:true});writeFileSync(join(paths.build,retention.ledger,name),id);
 return{units,id,base:paths.base,receipt:join(shared,retention.ledger,name),release:entered.release,exists:()=>existsSync(paths.base)};
}
