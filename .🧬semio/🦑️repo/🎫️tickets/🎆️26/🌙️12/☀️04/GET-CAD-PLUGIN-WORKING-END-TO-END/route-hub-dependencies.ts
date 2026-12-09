import {readFileSync,writeFileSync} from "node:fs";
const path="🌎️hub/🧪️testing/🎛️run/🟦️.ts",source=readFileSync(path,"utf8"),before='withJavascriptDependencyReadStorageV1(workspace,invocation,phaseControl,".",',after='withHubSelectedDependenciesV1(invocation,phaseControl,cadBudget.cadRoot,';
if(source.split(before).length!==2)throw Error("Unexpected Hub dependency boundary");writeFileSync(path,source.replace(before,after));
