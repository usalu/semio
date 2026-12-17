from pathlib import Path
import difflib,sys
T=Path(__file__).parent
p=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🟦️.ts')
d=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🟦️.ts')
a=p.read_text();b=d.read_text();birth=a;dev=b

def replace(s,old,new):
 assert s.count(old)==1,(old,s.count(old));return s.replace(old,new,1)
birth=replace(birth,' const child=rootDevPlaygroundPreparedChildV1(argv);\n if(!child)return capabilities;', ''' const request=rootDevPlaygroundRequestV1(argv);
 const child=request?.guardedStage?["dev","playground",request.variant,request.renderer,request.profile,"--source-cut"]:rootDevPlaygroundPreparedChildV1(argv);
 if(!child)return capabilities;''')
birth=replace(birth,'  const { generatedScanPortsV1 } = await import("../📡️scan-feed/🟦️.ts");', '  if (request.guardedStage) return capabilities;\n  const { generatedScanPortsV1 } = await import("../📡️scan-feed/🟦️.ts");')
marker='      const { issueRepositoryScriptProvidersV1 } = await import("../../🏃️process/🔌️providers/🟦️.ts");'
start=dev.index('    if (segments[0] === "playground")');end=dev.index('    if (segments[0] === "time-travel")',start);chunk=dev[start:end]
chunk=replace(chunk,marker, '      requireGuardedPlaygroundParentV1(request, this.implementationRoot, workspace);\n'+marker)
chunk=replace(chunk,'        if (request.sourceCut) {','''        if (request.guardedStage) {
          const {withPreparedPlaygroundCutChildV1} = await import("./🎮️playground/📸️prepared/🟦️.ts");
          return withPreparedPlaygroundCutChildV1(workspace, this.invocation, argv, control, {stdout:process.stdout,stderr:process.stderr});
        }
        if (request.sourceCut) {''')
dev=dev[:start]+chunk+dev[end:]
# Hoisted helper is deliberately placed before the class entry, with no side effects.
i=dev.index('\nexport class ')
dev=dev[:i]+'''
/** 🧭️ Restricts guarded requests to the Original live workspace dispatch. */
export function requireGuardedPlaygroundParentV1(request:Readonly<{guardedStage?:unknown}>,implementationRoot:string,workspace:string):void {
 if(request.guardedStage&&resolve(implementationRoot)!==resolve(workspace))throw Error("Guarded playground requires its original workspace parent");
}
'''+dev[i:]
if '--birth' in sys.argv:sys.stdout.write(birth)
elif '--dev' in sys.argv:sys.stdout.write(dev)
else:(T/'guarded-dispatch.patch').write_text(''.join(''.join(difflib.unified_diff(x.splitlines(True),y.splitlines(True),fromfile='a/'+str(f),tofile='b/'+str(f))) for f,x,y in [(p,a,birth),(d,b,dev)]))
