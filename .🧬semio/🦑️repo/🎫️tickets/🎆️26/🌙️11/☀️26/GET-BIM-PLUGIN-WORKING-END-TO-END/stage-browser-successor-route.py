from pathlib import Path
import difflib,json
root=Path.cwd()
ticket=Path(__file__).parent
repo=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev')
schema=repo/'🌱️birth/🧬️schema/🔣️.json'
path=repo/'🟦️.ts'
before=(root/schema).read_text()
old='"not": {"anyOf": [{"required": ["sourceCut"]}, {"required": ["publishedEmitter"]}, {"required": ["freshLane"]}]}'
new='"not": {"anyOf": [{"required": ["publishedEmitter"]}, {"required": ["freshLane"]}]},\n            "allOf": [{"if": {"required": ["sourceCut"]}, "then": {"required": ["sourceCutDigest"], "properties": {"renderer": {"const": "react"}, "profile": {"const": "prototype"}}}}]'
if before.count(old)!=1:raise ValueError('Schema preimage mismatch')
after=before.replace(old,new,1)
diff=list(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile='a/'+str(schema),tofile='b/'+str(schema)))
before=(root/path).read_text()
old='''        if (request.sourceCut) {
          if (resolve(this.implementationRoot) === resolve(workspace)) {'''
new='''        if (request.sourceCut) {
          if(request.serveExisting&&resolve(this.implementationRoot)===resolve(workspace)){
            if(!request.sourceCutDigest)throw Error("Exact retained successor cut required");
            const {runRetainedBrowserSuccessorV1}=await import("./🎮️playground/🤝️successor/🟦️.ts");
            return runRetainedBrowserSuccessorV1(workspace,this.invocation,argv,request.sourceCutDigest,async identity=>{console.log(JSON.stringify({version:1,kind:"retained-browser-successor-ready",...identity}));});
          }
          if (resolve(this.implementationRoot) === resolve(workspace)) {'''
if before.count(old)!=1:raise ValueError('Route preimage mismatch')
after=before.replace(old,new,1)
diff.extend(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile='a/'+str(path),tofile='b/'+str(path)))
(ticket/'browser-successor-route.patch').write_text(''.join(diff))
print('Staged explicit exact-cut successor command route; production unchanged.')

