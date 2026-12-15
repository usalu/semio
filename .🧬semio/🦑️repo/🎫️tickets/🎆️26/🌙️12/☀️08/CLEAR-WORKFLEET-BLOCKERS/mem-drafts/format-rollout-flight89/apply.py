import os
ROOT=os.environ.get("SEMIO_ROOT","/Users/ueli/Documents/semio")
MCP=ROOT+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/"
def sub(p,a,b):
    t=open(p,encoding="utf-8").read();assert t.count(a)==1,(p,a[:60],t.count(a));open(p,"w",encoding="utf-8").write(t.replace(a,b))
p=MCP+"🔨️build/📦️release/🟦️.ts"
sub(p,'import schema from "./🔣️.json" with {type:"json"};','import schema from "./🔣️.json" with {type:"json"};\nimport capacitySchema from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json" with {type:"json"};')
sub(p,'const receiptName=schema.definitions.publication.const.filename;','const receiptName=schema.definitions.publication.const.filename;\n\n/** 🚦️ The grant format of the host capacity ledger the frozen binary reads and writes (`Protocol.grantFormat` of the schema it is built from); the receipt carries it so that the reader of a host raises the format its writers use only to what the installed binary reads.\n * @see ../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts `hostGrantWriteFormatV1` */\nexport const repoReleaseGrantFormatV1:number=capacitySchema.definitions.Protocol.const.grantFormat;')
sub(p,'observation:view.observationSha256,binary:','observation:view.observationSha256,grantFormat:repoReleaseGrantFormatV1,binary:')
t=open(MCP+"🔨️build/📦️release/🧪️tests/🟦️.ts",encoding="utf-8").read()
t=t.replace('import {priorRepoReleaseForSourceVerificationV1,repoReleaseInputsV1,','import {priorRepoReleaseForSourceVerificationV1,repoReleaseGrantFormatV1,repoReleaseInputsV1,',1)
t=t.replace('import schema from "../🔣️.json" with {type:"json"};','import schema from "../🔣️.json" with {type:"json"};\nimport capacitySchema from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json" with {type:"json"};\nimport {verifyNativeReleaseReceiptV1} from "../../../📥️installation/✅️verification/🟨️.mjs";',1)
t+=open(os.path.dirname(os.path.abspath(__file__))+"/writer-test.ts",encoding="utf-8").read()
open(MCP+"🔨️build/📦️release/🧪️tests/🟦️.ts","w",encoding="utf-8").write(t)
print("applied writer")
