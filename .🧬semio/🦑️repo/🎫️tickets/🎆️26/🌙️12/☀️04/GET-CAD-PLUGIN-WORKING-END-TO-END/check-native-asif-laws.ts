import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {nativeUnpublishedAsifInactiveV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/📦️unpublished/🟦️.ts";
import {nativeAsifSynthesizedUnmountedV1, nativeAsifSynthesizedInventoryV1, nativeAsifNoMountDeviceV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🔶️asif/🛡️format/🟦️.ts";

const groups = [
  ["/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/📦️unpublished/🧪️tests/🔣️.json", "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/📦️unpublished/🧪️tests/🐍️.py", nativeUnpublishedAsifInactiveV1],
  ["/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🔶️asif/🛡️format/🧪️tests/unmounted-synthesized.json", "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🔶️asif/🛡️format/🧪️tests/unmounted-synthesized.py", nativeAsifSynthesizedUnmountedV1],
] as const;
for(const [data, oracle, predicate] of groups){
 const bytes=readFileSync(data,"utf8"), cases=JSON.parse(bytes);
 const independent=spawnSync("/usr/bin/python3",["-I",oracle],{input:bytes,encoding:"utf8"});
 if(independent.status!==0)throw Error(independent.stderr);
 const expected=JSON.parse(independent.stdout);
 for(const row of cases) if(predicate(row.input)!==row.expected||expected[row.id]!==row.expected)throw Error(JSON.stringify(row));
 console.log(JSON.stringify({cases:cases.length, fixture:data.slice(data.lastIndexOf("/")+1), independent:"Python"}));
}
const source=JSON.parse(readFileSync("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🔶️asif/🛡️format/🧪️tests/unmounted-synthesized.json","utf8"))[0].input;
const inventory={images:source.rows.map((row:any)=>({"image-path":row.image,"system-entities":row.entities.map((e:any)=>({"dev-entry":e.device,...e.mount===null?{}:{"mount-point":e.mount}}))}))};
const info={Containers:[{ContainerReference:"disk5",DesignatedPhysicalStore:"disk4s2",PhysicalStores:[{DeviceIdentifier:"disk4s2"}],Volumes:[{DeviceIdentifier:"disk5s1"}]}]};
if(!nativeAsifSynthesizedInventoryV1(inventory,info,source.image,source.device,source.name,source.before,source.after,"unmounted"))throw Error("actual topology declined");
if(nativeAsifSynthesizedInventoryV1(inventory,{Containers:[{...info.Containers[0],PhysicalStores:[{DeviceIdentifier:"disk99s2"}]}]},source.image,source.device,source.name,source.before,source.after,"unmounted"))throw Error("foreign store accepted");
const bytes=103079215104,device="disk5";
if(nativeAsifNoMountDeviceV1({entries:[{device,content:"",size:bytes}],expectedBytes:bytes,info:{device,parent:device,bus:"Disk Image",kind:"Virtual",whole:true,internal:false,mount:"",content:"",size:bytes}})!=="/dev/disk5")throw Error("actual no-mount fields declined");
console.log(JSON.stringify({realNoMountFields:true,workerTopology:true,foreignStoreRefused:true}));