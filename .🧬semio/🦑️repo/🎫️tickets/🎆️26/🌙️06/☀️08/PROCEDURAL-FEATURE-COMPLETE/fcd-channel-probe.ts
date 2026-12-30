import {descriptorAppChannelVersionV1,descriptorContractOfV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🛂️descriptor-verification/⚖️judged-contract/🟦️.ts";
const root=process.cwd(),cut="/Users/ueli/.l/3f08/c/fcd5b40dd5ba";
console.log(JSON.stringify({cut,channel:descriptorAppChannelVersionV1(descriptorContractOfV1(cut,root))}));
import {hostAppChannel} from "/Users/ueli/Documents/semio/🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🧷️source/🟦️.ts";
console.log(JSON.stringify({host:hostAppChannel(cut,descriptorAppChannelVersionV1(descriptorContractOfV1(cut,root)))}));
