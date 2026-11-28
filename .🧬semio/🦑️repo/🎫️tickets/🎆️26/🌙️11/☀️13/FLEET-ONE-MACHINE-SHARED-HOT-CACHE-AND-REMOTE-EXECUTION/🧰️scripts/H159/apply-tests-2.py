import sys,os
sys.path.insert(0,os.path.dirname(__file__))
from lib import *
B=LIB+"🏗️build/"
C=B+"🌐️remote-execution/🚀️offload/🔬️checkout-test/"
S="stage-1"
T=B+"🔬️test-file/🧪️tests/🌐️remote/🟦️.ts"
edit(S,T,'import {renderTestFileResultV1,validateTestFileDocumentV1,type TestFileResultV1,type TestFileRouteV1} from "../../🟦️.ts";','import {renderTestFileResultV1,validateTestFileDocumentV1,type TestFilePolicyV1,type TestFileResultV1,type TestFileRouteV1} from "../../🟦️.ts";\nimport policy from "../../🔣️.json" with {type:"json"};')
