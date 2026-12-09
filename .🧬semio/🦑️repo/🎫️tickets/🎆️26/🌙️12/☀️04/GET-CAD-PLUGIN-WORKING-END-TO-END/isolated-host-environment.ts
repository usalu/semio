import {readFileSync,writeFileSync} from "node:fs";
const path="🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts",source=readFileSync(path,"utf8");
const before='environment:Object.freeze({...environment,...retainedData?.environment,...sink.environment})}),scope:HostScopeV1={facts,...retainedSource?{retainedSource}:{},ledger:';
const after='environment:Object.freeze(isolatedBackend===undefined?{...environment,...retainedData?.environment,...sink.environment}:isolatedLocalHubEnvironmentV1(isolatedBackend,{...environment,...retainedData?.environment,...sink.environment}))}),scope:HostScopeV1={facts,...retainedSource?{retainedSource}:{},...isolatedBackend?{isolatedBackend}:{},ledger:';
if(source.split(before).length!==2)throw Error("Unexpected Host environment boundary");writeFileSync(path,source.replace(before,after));
