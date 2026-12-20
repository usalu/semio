/** 🎯️ Limits the smaller authored command reservation to the exact Cargo sync target. */
export function isExactCargoSyncV1(target:string,program:string,expected:string,args:readonly string[]):boolean{return target==="workspace:deps-cargo"&&program===expected&&args.length===2&&args[0]==="sync"&&args[1]==="cargo";}

/** 🎯️ Limits the smaller Hub scope to its exact ticket owner and command. */
export function isExactHubCargoSyncV1(target:string,program:string,expected:string,args:readonly string[]):boolean{return target==="workspace:deps-cargo"&&program===expected&&args.length===1&&args[0]==="sync";}

/** 🪢️ Admits only the authored script and manifest pair. */
export function isScopedCargoTupleV1(script:string,manifest:string):boolean{return script==="sync-hub-cargo.ts"&&manifest==="🌎️hub/Cargo.toml"||script==="sync-framework-cargo.ts"&&manifest==="🧰️framework/Cargo.toml"||script==="sync-din4108-cargo.ts"&&manifest==="✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.toml";}
