import {nativeImageAttachCommandV1, nativeImageHostMountOfV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/👤️owners/🟦️.ts";
import schema from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json" with {type:"json"};
const protocol=schema.definitions.ImageProtocol.const;
const expected=[
 [nativeImageAttachCommandV1("/i/m","/i/fixed.dmg",false), {program:"/usr/sbin/diskutil",args:["image","attach","--nobrowse","--mountOptions","owners","--mountPoint","/i/m","/i/fixed.dmg"]}],
 [nativeImageAttachCommandV1("/i/m","/i/fixed.dmg",true), {program:"/usr/bin/hdiutil",args:["attach","-nobrowse","-owners","on","-mountpoint","/i/m","/i/fixed.dmg"]}],
 [nativeImageHostMountOfV1("/dev/disk1 on /Volumes/i (apfs, noowners)","/Volumes/i/child").owners,false],
 [protocol.mountProgram,"/sbin/mount"],
 [protocol.attachAttempts,4],
 [protocol.attachBackoffMilliseconds,[2000,5000,10000]],
];
for(const [actual,wanted] of expected)if(JSON.stringify(actual)!==JSON.stringify(wanted))throw Error(JSON.stringify({actual,wanted}));
if(protocol.informationAttempts<2||protocol.informationMaximumBytes!==1048576||protocol.informationMaximumLines!==32768)throw Error("Bounded native image inventory configuration required");
console.log(JSON.stringify({policyVerified:true,checks:expected.length+1}));
