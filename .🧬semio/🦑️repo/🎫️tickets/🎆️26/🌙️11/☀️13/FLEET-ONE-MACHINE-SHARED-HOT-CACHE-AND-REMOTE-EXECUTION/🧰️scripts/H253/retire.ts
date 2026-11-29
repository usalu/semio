import {retireStaleUnitsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪢️supersession/🟦️.ts";
import {casRootV1,createCasStoreV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🗃️store/🟦️.ts";
const r=await retireStaleUnitsV1("/Users/ueli/Documents/semio/.cache/b/r/m/u",{workspace:"/Users/ueli/Documents/semio",mode:(process.argv[2] as "dry-run"|"enforce"),host:createCasStoreV1({root:casRootV1()})});
const {removedKeysList,examples,...rest}=r;console.log(JSON.stringify(rest));
