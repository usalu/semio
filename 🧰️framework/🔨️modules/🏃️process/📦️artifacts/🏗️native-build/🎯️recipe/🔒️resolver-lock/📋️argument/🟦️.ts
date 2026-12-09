import { basename, isAbsolute, resolve } from "node:path";
import { refuseNativeBuildV1 } from "../../../📖️texts/🟦️.ts";

export const CARGO_RESOLVER_LOCK_KEY_V1 = "resolver.lockfile-path=";

/** 📄️ Reads the exact alternate lock selected by a recorded Cargo command. */
export function cargoResolverLockPathV1(args:readonly string[]):string|undefined{
 const tail=args.indexOf("--"),selected=tail<0?args:args.slice(0,tail);
 const paths=selected.map((arg,index)=>arg==="--config"?selected[index+1]:arg.startsWith("--config=")?arg.slice(9):undefined).filter((arg):arg is string=>arg?.startsWith(CARGO_RESOLVER_LOCK_KEY_V1)===true);
 if(!paths.length)return;
 if(paths.length!==1)throw refuseNativeBuildV1("invalid","recipe.one-exact-recorded-cargo-resolver-lock-required");
 const path:unknown=JSON.parse(paths[0]!.slice(CARGO_RESOLVER_LOCK_KEY_V1.length));
 if(typeof path!=="string"||!isAbsolute(path)||resolve(path)!==path||basename(path)!=="Cargo.lock")throw refuseNativeBuildV1("invalid","recipe.canonical-recorded-cargo-resolver-lock-required");
 return path;
}
