import sys,os
sys.path.insert(0,os.path.dirname(__file__))
from lib import *
B=LIB+"🏗️build/"
C=B+"🌐️remote-execution/🚀️offload/🔬️checkout-test/"
S="stage-1"
K=C+"🧪️tests/🟦️.ts"
edit(S,K,'import {checkoutTestFaultOfV1,followCheckoutTestChunksV1,offloadCheckoutTestV1} from','import type {TestFileNeedsOutcomeV1} from "../../../../🔬️test-file/🧰️needs/🟦️.ts";\nimport {checkoutTestFaultOfV1,checkoutTestUnmetOfV1,followCheckoutTestChunksV1,offloadCheckoutTestV1} from')
edit(S,K,'busyFor?:number;others?:Readonly<Record<string,Partial<CheckoutTestReplicaV1>>>}>={}){','busyFor?:number;needsFor?:Readonly<Record<string,()=>Promise<TestFileNeedsOutcomeV1>>>;others?:Readonly<Record<string,Partial<CheckoutTestReplicaV1>>>}>={}){')
edit(S,K,'waitMilliseconds:input.wait??0,pollMilliseconds:1,sleep:async()=>{}}),tests=build(worker)','waitMilliseconds:input.wait??0,pollMilliseconds:1,sleep:async()=>{},...input.needsFor?.[own.origin]===undefined?{}:{needs:input.needsFor[own.origin]!}}),tests=build(worker)')
T=B+"🔬️test-file/🧪️tests/🌐️remote/🟦️.ts"
edit(S,T,'import {renderTestFileResultV1,validateTestFileDocumentV1,type TestFileResultV1,type TestFileRouteV1} from "../../🟦️.ts";','import {renderTestFileResultV1,validateTestFileDocumentV1,type TestFilePolicyV1,type TestFileResultV1,type TestFileRouteV1} from "../../🟦️.ts";\nimport policy from "../../🔣️.json" with {type:"json"};')
