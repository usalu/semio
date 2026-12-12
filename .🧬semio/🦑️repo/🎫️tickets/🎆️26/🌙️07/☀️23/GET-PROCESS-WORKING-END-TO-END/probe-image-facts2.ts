import {repositoryCacheBudgetV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {nativeFreeSpaceSyncV1,nativePartitionOfV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {nativeImageShardPartitionOfV1,readNativeImageShardLedgerV1,nativeImageShardFoldV1,nativeImageShardLayoutsV1,measureNativeImageShardFreeV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
const ws="/Users/ueli/Documents/semio";
const d=repositoryCacheBudgetV1(ws).partitions.rust.directory;console.log(d);
try{console.log(JSON.stringify(nativePartitionOfV1(d+"/m")),JSON.stringify(nativeFreeSpaceSyncV1(d+"/m")));}catch(e){console.log("E1",String(e).slice(0,300));}
try{console.log(nativeImageShardPartitionOfV1(d+"/m"));const live=nativeImageShardFoldV1(readNativeImageShardLedgerV1(d));for(const l of nativeImageShardLayoutsV1(d,live))console.log(l.id,JSON.stringify(measureNativeImageShardFreeV1(l)));}catch(e){console.log("E2",String(e).slice(0,300));}
