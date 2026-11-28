/** H146: runs one test file on an idle fleet worker through the production remote port and prints the whole outcome. usage: bun offload-one.ts <file> [seconds] */
import {createTestFileRemoteV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🌐️remote/🟦️.ts";
const file=process.argv[2]!,seconds=Number(process.argv[3]??300);
const remote=await createTestFileRemoteV1("/Users/ueli/Documents/semio",{...process.env,SEMIO_TEST_FILE_OFFLOAD:"always"} as never);
if(remote===undefined)throw Error("offload disabled");
const o=await remote(file,seconds*1000,{language:"en",notice:line=>console.error("notice:",line)});
console.log(JSON.stringify(o,null,1).slice(0,600000));
process.exit(0);
