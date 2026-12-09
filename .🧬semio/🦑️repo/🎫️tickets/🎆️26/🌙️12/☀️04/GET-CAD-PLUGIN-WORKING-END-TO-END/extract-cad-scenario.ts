import ts from "typescript";
import {readFileSync,writeFileSync} from "node:fs";
const directory="🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root", adapter=directory+"/🟦️.ts", scenario=directory+"/🏃️scenario.ts", harness="🌎️hub/🧪️tests/🤝️two-client-document/🧰️scenario-harness/🟦️.ts";
function convert(source:string,path:string){
 const file=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS),edits:{start:number;end:number;text:string}[]=[];
 function visit(node:ts.Node){
  if(ts.isCallExpression(node)&&ts.isPropertyAccessExpression(node.expression)){
   const method=node.expression.name.text;let inner:ts.Expression=node.expression.expression,negative=false;
   if(ts.isPropertyAccessExpression(inner)&&inner.name.text==="not"){negative=true;inner=inner.expression;}
   if(ts.isCallExpression(inner)&&ts.isIdentifier(inner.expression)&&inner.expression.text==="expect"){
    const actual=inner.arguments[0]?.getText(file),expected=node.arguments[0]?.getText(file),message=inner.arguments[1]?.getText(file);if(!actual||!expected)throw Error("Unsupported matcher "+node.getText(file));
    const suffix=message?`, ${message}`:"";let replacement:string;
    if(method==="toBe")replacement=`assert.${negative?"notStrictEqual":"strictEqual"}(${actual}, ${expected}${suffix})`;
    else if(method==="toEqual"&&!negative)replacement=`assert.deepStrictEqual(${actual}, ${expected}${suffix})`;
    else if(method==="toContain"&&!negative)replacement=`assert.ok((${actual}).includes(${expected})${suffix})`;
    else if(method==="toMatch"&&!negative)replacement=`assert.match(${actual}, ${expected}${suffix})`;
    else throw Error("Unsupported matcher "+node.getText(file));
    edits.push({start:node.getStart(file),end:node.end,text:replacement});return;
   }
  }
  ts.forEachChild(node,visit);
 }
 visit(file);if(!edits.length)throw Error("No assertions found in "+path);for(const edit of edits.sort((a,b)=>b.start-a.start))source=source.slice(0,edit.start)+edit.text+source.slice(edit.end);return source;
}
let source=readFileSync(adapter,"utf8");
const start=`describe.skipIf(process.env.HUB_E2E !== "1" || process.env.HUB_CAD_ROOT_E2E !== "1")("authenticated CAD root", () => {\n  it("creates a CAD root and opens the same genesis for two independent authors", async () => {\n    await receiveScriptProcessInvocation(process.env, invocation => {\n      if (process.env.HUB_E2E_BACKEND !== "sqlite") throw Error("CAD root gate requires its isolated sqlite backend");\n      const phase = scriptCompilerAdmissionControlV1(invocation, "hub:cad-root-e2e", 0);\n      return withBuiltLocalHubHostV1`;
const end=`      );\n    });\n    console.log(CAD_ROOT_COMPLETION_MARKER_V1);\n  }, HUB_CAD_ROOT_TEST_MILLISECONDS_V1);\n});`;
if(!source.includes(start)||!source.includes(end))throw Error("Unexpected scenario boundaries");
source=source.replace('import { CAD_ROOT_COMPLETION_MARKER_V1 } from "../../../🧪️testing/🎛️run/🧾️completion/🟦️.ts";\n',"").replace('import { HUB_CAD_ROOT_TEST_MILLISECONDS_V1 } from "../../../🧪️testing/🎛️run/📏️budget/🟦️.ts";\n',"").replace('import { describe, expect, it } from "vitest";', 'import assert from "node:assert/strict";').replace('import { receiveScriptProcessInvocation, scriptInvocationEnvironment } from "@semio-tech/process/routing";', 'import { requireIssuedResourceControlInvocationV1, scriptInvocationEnvironment, type ScriptInvocation } from "@semio-tech/process/routing";\nimport type { ResourceLeaseControl } from "@semio-tech/process/leases";').replace('import { scriptCompilerAdmissionControlV1 } from "@semio-tech/process/compiler-capacity";\n',"");
source=source.replace(start,'/** 📐️ Runs the actual isolated CAD scenario under the carried invocation and control. */\nexport async function runAuthenticatedCadRootV1(invocation:ScriptInvocation,phase:ResourceLeaseControl,backend:"sqlite"):Promise<void>{\n      requireIssuedResourceControlInvocationV1(phase,invocation);\n      if(backend!=="sqlite")throw Error("CAD root gate requires its isolated sqlite backend");\n      await withBuiltLocalHubHostV1').replace(end,'      );\n}');
source=convert(source,scenario);let shared=readFileSync(harness,"utf8");shared=convert(shared.replace('import { expect } from "vitest";','import assert from "node:assert/strict";'),harness);
writeFileSync(scenario,source);writeFileSync(harness,shared);
writeFileSync(adapter,`/** 📐️ Vitest adapter for the shared authenticated CAD root scenario. */\nimport {describe,it} from "vitest";\nimport {receiveScriptProcessInvocation} from "@semio-tech/process/routing";\nimport {scriptCompilerAdmissionControlV1} from "@semio-tech/process/compiler-capacity";\nimport {HUB_CAD_ROOT_TEST_MILLISECONDS_V1} from "../../../🧪️testing/🎛️run/📏️budget/🟦️.ts";\nimport {CAD_ROOT_COMPLETION_MARKER_V1} from "../../../🧪️testing/🎛️run/🧾️completion/🟦️.ts";\nimport {runAuthenticatedCadRootV1} from "./🏃️scenario.ts";\n\ndescribe.skipIf(process.env.HUB_E2E!=="1"||process.env.HUB_CAD_ROOT_E2E!=="1")("authenticated CAD root",()=>{\n it("creates a CAD root and opens the same genesis for two independent authors",async()=>{\n  if(process.env.HUB_E2E_BACKEND!=="sqlite")throw Error("CAD root gate requires its isolated sqlite backend");\n  await receiveScriptProcessInvocation(process.env,invocation=>runAuthenticatedCadRootV1(invocation,scriptCompilerAdmissionControlV1(invocation,"hub:cad-root-e2e",0),"sqlite"));\n  console.log(CAD_ROOT_COMPLETION_MARKER_V1);\n },HUB_CAD_ROOT_TEST_MILLISECONDS_V1);\n});\n`);
