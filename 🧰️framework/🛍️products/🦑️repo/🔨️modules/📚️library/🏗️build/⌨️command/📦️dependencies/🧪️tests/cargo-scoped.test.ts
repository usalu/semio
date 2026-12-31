import {test,expect} from "bun:test";
import {withRepositoryLockedCargoFetchV1} from "../../../../🏃️process/🦀️cargo/📥️dependencies/🟦️.ts";
import {nativeDependencyArgsV1} from "../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts";

test("locked fetch rejects lock refresh and unrelated manifests before admission",async()=>{
 const base={manifest:"/repo/Cargo.toml",consumption:{kind:"resolution"}};
 for(const args of [["update","--locked","--manifest-path","/repo/Cargo.toml"],["fetch","--manifest-path","/repo/Cargo.toml"],["fetch","--locked","--manifest-path","/repo/other/Cargo.toml"],["fetch","--locked","--manifest-path","/repo/Cargo.toml","--all"]])
  await expect(withRepositoryLockedCargoFetchV1({...base,args} as never,async()=>{})).rejects.toThrow("One exact locked Cargo fetch required");
});
