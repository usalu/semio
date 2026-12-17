from pathlib import Path
import difflib,hashlib,sys,zipfile
root=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev')
sp=root/'🌱️birth/🧬️schema/🔣️.json';pp=root/'🌱️birth/📨️playground-request/🟦️.ts';cp=root/'🟦️.ts';vp=root/'🎮️playground/🟦️.ts';op=root/'📸️cut/🟦️.ts';bp=root/'🌱️birth/🟦️.ts'
z=Path(__file__).parent/'🗑️generated/playground-request-current-base.zip'
with zipfile.ZipFile(z) as f: parser=f.read('peer/6fe6f229ffa3da1c41cd96a536cfbd96bd52499144c91e058b96391217cc79fe')
assert hashlib.sha256(parser).hexdigest()=='6fe6f229ffa3da1c41cd96a536cfbd96bd52499144c91e058b96391217cc79fe'
parser=parser.decode();schema=sp.read_text()
def replace(s,a,b):
 assert s.count(a)==1,(a,s.count(a));return s.replace(a,b,1)
newschema=replace(schema,'        "sourceCutFlag": "--source-cut",\n        "sourceCutScopes":', '        "sourceCutFlag": "--source-cut",\n        "guardedStageFlag": "--guarded-stage",\n        "guardedStageDigestFlag": "--guarded-stage-digest",\n        "sourceCutScopes":')
newschema=replace(newschema,'        "sourceCutComponent": {\n          "enum": ["gis", "norm"]\n        },', '''        "sourceCutComponent": {
          "enum": ["gis", "norm"]
        },
        "guardedStage": {
          "type": "object",
          "additionalProperties": false,
          "required": ["directory", "digest"],
          "properties": {
            "directory": {"type": "string", "minLength": 1, "maxLength": 256, "pattern": "^(?:/|[A-Za-z]:[\\\\\\\\/]|\\\\\\\\\\\\\\\\)[^\\\\u0000]*$"},
            "digest": {"type": "string", "pattern": "^[0-9a-f]{64}$"}
          }
        },''')
newschema=replace(newschema,'      "allOf": [\n        {\n          "if": {"required": ["serveExisting"]', '''      "allOf": [
        {
          "if": {"required": ["guardedStage"]},
          "then": {
            "required": ["sourceCut"],
            "properties": {"variant": {"enum": ["s", "draw"]}, "renderer": {"const": "react"}, "profile": {"const": "prototype"}},
            "not": {"anyOf": [{"required": ["sourceCutDigest"]}, {"required": ["sourceCutComponent"]}, {"required": ["freshLane"]}, {"required": ["publishedEmitter"]}, {"required": ["serveExisting"]}]}
          }
        },
        {
          "if": {"required": ["serveExisting"]''')
newparser=replace(parser,'import schema from', 'import {isAbsolute} from "node:path";\nimport schema from')
newparser=replace(newparser,'publishedEmitter?: string; sourceCut?: true;', 'publishedEmitter?: string; guardedStage?: Readonly<{directory:string;digest:string}>; sourceCut?: true;')
newparser=replace(newparser,'publishedEmitterFlag, sourceCutFlag, freshLaneFlag', 'publishedEmitterFlag, sourceCutFlag, guardedStageFlag, guardedStageDigestFlag, freshLaneFlag')
newparser=replace(newparser,'let publishedEmitter: string | undefined, sourceCut = false,', 'let guardedStageDirectory:string|undefined,guardedStageDigest:string|undefined;\n  let publishedEmitter: string | undefined, sourceCut = false,')
newparser=replace(newparser,'    if (flag === freshLaneFlag && !freshLane)', '''    if (flag === guardedStageFlag && guardedStageDirectory === undefined && argv[index + 1] !== undefined) guardedStageDirectory = argv[++index];
    else if (flag === guardedStageDigestFlag && guardedStageDigest === undefined && argv[index + 1] !== undefined) guardedStageDigest = argv[++index];
    else if (flag === freshLaneFlag && !freshLane)''')
newparser=replace(newparser,'  if (sourceCut && freshLane) return null;', '''  if (sourceCut && freshLane) return null;
  if ((guardedStageDirectory === undefined)!==(guardedStageDigest === undefined)) return null;
  if (guardedStageDirectory !== undefined && (!isAbsolute(guardedStageDirectory) || guardedStageDirectory.includes("\\0"))) return null;''')
newparser=replace(newparser,'const request = { variant, renderer, profile,', 'const request = { variant, renderer, profile, ...(guardedStageDirectory === undefined ? {} : {guardedStage:{directory:guardedStageDirectory,digest:guardedStageDigest}}),')
newparser += '''
/** 🚧️ Refuses guarded execution until its prepared source and stage custody are connected. */
export function requirePlaygroundRequestExecutableV1(request:PlaygroundServeRequestV1):void {
  if (request.guardedStage) throw Error("Guarded playground execution is not yet available");
}
'''
command=cp.read_text();newcommand=replace(command,'const { rootDevPlaygroundRequestV1 } = await import("./🌱️birth/📨️playground-request/🟦️.ts");','const { rootDevPlaygroundRequestV1, requirePlaygroundRequestExecutableV1 } = await import("./🌱️birth/📨️playground-request/🟦️.ts");')
newcommand=replace(newcommand,'      const { readNativeCallerAuthorityV1 } = await import(', '      requirePlaygroundRequestExecutableV1(request);\n      const { readNativeCallerAuthorityV1 } = await import(')
serve=vp.read_text();newserve=replace(serve,'  if (!request) throw refuseDevV1("failed","playground.usage-dev-playground-variant-react-wgpu-native");','  if (!request) throw refuseDevV1("failed","playground.usage-dev-playground-variant-react-wgpu-native");\n  if (request.guardedStage) throw Error("Guarded playground execution is not yet available");')
birth=bp.read_text();newbirth=replace(birth,'  if (!request) return null;\n  if (environment.SEMIO_BUILD_MODE', '  if (!request) return null;\n  if (request.guardedStage) throw Error("Guarded playground execution is not yet available");\n  if (environment.SEMIO_BUILD_MODE')
owner=op.read_text();newowner=replace(owner,' if(!request?.sourceCut)throw refuseDevV1("invalid","cut.exact-react-playground-source-cut-request-required");',' if(!request?.sourceCut)throw refuseDevV1("invalid","cut.exact-react-playground-source-cut-request-required");\n if(request.guardedStage)throw Error("Guarded playground execution is not yet available");')
if '--parser' in sys.argv:sys.stdout.write(newparser)
elif '--schema' in sys.argv:sys.stdout.write(newschema)
else:
 out=Path(__file__).with_name('guarded-request-schema-parser.patch')
 out.write_text(''.join(''.join(difflib.unified_diff(a.splitlines(True),b.splitlines(True),fromfile='a/'+str(p),tofile='b/'+str(p))) for p,a,b in [(sp,schema,newschema),(pp,parser,newparser),(cp,command,newcommand),(vp,serve,newserve),(op,owner,newowner),(bp,birth,newbirth)]))
