import {nativeSessionChainV1,type NativeChainRequestV1} from "./🟦️.ts";

/** 🏁️ The verb the native session runs once per launch (`<bun> entry.ts '<request json>'`): answers the environment block as one JSON object on the standard output, always exit status 0 (a refusal is the block `{SEMIO_UNIT_CACHE:"off"}`). */
const request=JSON.parse(process.argv[2]??"{}") as NativeChainRequestV1;
process.stdout.write(JSON.stringify(nativeSessionChainV1(request,process.env))+"\n");
