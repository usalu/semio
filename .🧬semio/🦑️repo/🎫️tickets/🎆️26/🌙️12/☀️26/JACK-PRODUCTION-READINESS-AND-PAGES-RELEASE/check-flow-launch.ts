import {receiveScriptProcessInvocation} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {readScriptProviderMapV1,SCRIPT_PROVIDERS_ENV} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔌️providers/🟦️.ts";
const result:any={envelopePresent:process.env.SEMIO_SCRIPT_PROCESS_INVOCATION!==undefined,providerDesignationPresent:process.env[SCRIPT_PROVIDERS_ENV]!==undefined};
try{await receiveScriptProcessInvocation(process.env,async()=>{result.received=true})}catch(e){result.invocationError=String(e)}
try{result.providerNames=Object.keys(readScriptProviderMapV1(process.env).providers)}catch(e){result.providerError=String(e)}
console.log(JSON.stringify(result));
