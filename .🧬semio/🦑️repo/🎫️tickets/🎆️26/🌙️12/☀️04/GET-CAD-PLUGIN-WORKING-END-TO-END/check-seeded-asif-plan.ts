import {nativeImageBirthPlanV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🔶️asif/🟦️.ts";
import {captureNativeImageBodyCommandV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts";
const bytes=103079215104, plan=nativeImageBirthPlanV1({asif:true,filesystemBytes:bytes,image:"/i/fixed.dmg",seed:"/tmp/seed",staging:"/tmp/staging"});
const compact=plan.steps.map(step=>[step.program,...step.args]);
const wanted=[
 ["/usr/bin/hdiutil","create","-size","64m","-format","UDRW","-nospotlight","-fs","Case-sensitive APFS","-volname","semio","-srcfolder","/tmp/seed","/tmp/staging/seed.dmg"],
 ["/usr/sbin/diskutil","image","create","from","--format","ASIF","/tmp/staging/seed.dmg","/i/fixed.dmg"],
 ["/usr/sbin/diskutil","image","resize","--size",String(bytes),"/i/fixed.dmg"],
];
if(JSON.stringify(wanted)!==JSON.stringify(compact)||typeof captureNativeImageBodyCommandV1!=="function")throw Error(JSON.stringify(compact));
console.log(JSON.stringify({seededProducerLoaded:true,checkedCommands:compact.length}));
