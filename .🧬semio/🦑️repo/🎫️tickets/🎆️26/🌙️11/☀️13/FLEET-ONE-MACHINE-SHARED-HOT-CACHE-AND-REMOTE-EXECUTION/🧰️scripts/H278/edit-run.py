"""H278: the door of every repo invocation registers its process as a live writer of the tickets it works in: a new exported wrapper stands before the unchanged invocation body, which keeps its documentation under the name runInvocationV1. usage: python3 edit-run.py <run/🟦️.ts>"""
import re,sys
p=sys.argv[1];s=open(p,encoding="utf8").read()
assert "withDriverWritersV1" not in s
head=re.search(r"export async function runRepoInvocationV1\(options:(Readonly<\{.*?\}>)\):Promise<void>\{\n",s)
assert head
doc=s.rfind("/**",0,head.start());assert s[doc:head.start()].count("\n")==1
wrapper=("export type RepoInvocationOptionsV1="+head.group(1)+";\n\n"
 "/** 🖊️ Runs one `repo` invocation as a live writer of the tickets it names: a command that writes (the commands of the driver writers policy) registers the process for the ticket folders of its arguments, option values, environment and working directory until it ends, so no cleanup of that ticket's generated output removes what it writes meanwhile.\n"
 " * @see ../../../🧼️workspace-cleanup/🖊️driver-writers/🟦️.ts */\n"
 "export async function runRepoInvocationV1(options:RepoInvocationOptionsV1):Promise<void>{\n"
 " const environment=options.environment??process.env;let verb:string|undefined;\n"
 " try{verb=parseBuildInvocationV1(options.args,environment).args[0];}catch{verb=undefined;}\n"
 " return withDriverWritersV1({root:options.root,args:options.args,environment,...verb===undefined?{}:{verb}},()=>runInvocationV1(options));\n"
 "}\n\n")
inner="async function runInvocationV1(options:RepoInvocationOptionsV1):Promise<void>{\n"
s=s[:doc]+wrapper+s[doc:head.start()]+inner+s[head.end():]
s=s.replace('import {join} from "node:path";','import {join} from "node:path";\nimport {parseBuildInvocationV1} from "../🟦️.ts";\nimport {withDriverWritersV1} from "../../../🧼️workspace-cleanup/🖊️driver-writers/🟦️.ts";',1)
open(p,"w",encoding="utf8").write(s)
