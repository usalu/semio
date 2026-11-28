import{writeFileSync}from"node:fs";
import{appendNativeImageShardEventV1,nativeImageShardFoldV1,nativeImageShardLayoutV1,readNativeImageShardLedgerV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
const directory=new URL("../../../../../../../.cache/b/r",import.meta.url).pathname,GiB=1073741824;
for(const id of["w","cargo","sealed"]){
 const record=nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory)).get(id)!;
 if(record.capacityBytes<=16*GiB)continue;
 appendNativeImageShardEventV1(directory,{type:"shrunk",id,capacityBytes:16*GiB,atMs:Date.now()});
 const layout=nativeImageShardLayoutV1(directory,record);writeFileSync(layout.receipt,JSON.stringify({version:1,id,key:layout.key,capacityBytes:16*GiB})+"\n");
}
console.log(JSON.stringify([...nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory)).values()].map(row=>[row.id,row.capacityBytes/GiB])));
