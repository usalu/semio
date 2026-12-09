import {readFileSync,writeFileSync} from "node:fs";
const path="🌎️hub/🚀️local-bootstrap/🎛️host/🧪️tests/snapshot-host.test.ts",source=readFileSync(path,"utf8"),before='requireIssuedResourceControlInvocationV1:()=>{},readNativeCallerAuthorityV1:',after='requireIssuedResourceControlInvocationV1:()=>{},prepareOwnedNodeNativeV1:()=>{},readNativeCallerAuthorityV1:';
if(source.split(before).length!==2)throw Error("Unexpected snapshot law ports");writeFileSync(path,source.replace(before,after));
