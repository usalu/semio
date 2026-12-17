"""🔏 Stage the workspace-bound guarded generation reader and cooperating land writers."""

import hashlib
import json
from pathlib import Path
import sys
import zipfile

ticket = Path(__file__).resolve().parent
source = Path(sys.argv[1])
schema = source.parent / '🧬️schema/🔣️.json'
original = source.read_bytes()
language = schema.read_bytes()
bases = {str(path): hashlib.sha256(body).hexdigest() for path, body in [(source, original), (schema, language)]}
assert list(bases.values()) == [
    'a07577131e356d0a00f818476c30e6362fcbbe3a8bd6d53c12b69949d8bb1f10',
    '87c4a7a144002fbb7be69dc997b084d1c5fdf533d4ec6651560450a02fa73293',
]
implementation = original.decode()
implementation = implementation.replace(
    'import {appendFileSync,closeSync,',
    'import {appendFileSync,closeSync,constants,lstatSync,opendirSync,realpathSync,',
    1,
)
implementation = 'import {preparePersistentPhysicalLockV1} from "../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";\n'+implementation
implementation = implementation.replace('deletes:readonly string[];after?', 'deletes:readonly string[];workspace?:string;after?', 1)

def bind_writer(program, name, end):
    """🧷 Stamp new stages and serialize their existing physical writes."""
    start = program.index(' const stage=existsSync', program.index(f'export function {name}('))
    stop = program.index(end, start)
    body = program[start:stop]
    stamp = 'const workspace=landStageWorkspaceV1(root);'
    assert body.count('deletes:[]}') == 1
    body = body.replace('deletes:[]}', 'deletes:[],workspace}', 1)
    body = body.replace(' for(const input of paths)', ' if(stage.workspace!==undefined&&stage.workspace!==workspace)throw Error("Exact stage workspace required");\n for(const input of paths)', 1)
    return program[:start]+' mkdirSync(directory,{recursive:true});\n return withLandStageWriterV1(directory,directory=>{\n '+stamp+'\n'+body+' });\n'+program[stop:]

implementation = bind_writer(implementation, 'landCheckoutV1', '\n}\n\n/** 🗑️')
implementation = bind_writer(implementation, 'landDeleteV1', '\n}\n\nconst treeFiles')
marker = '\n/** 🔎️ The changeset of `repo land verify`'
assert implementation.count(marker) == 1
implementation = implementation.replace(marker, '\n'+(ticket/'land-stage-generation-dec12.ts').read_text()+marker)
contract = language.decode()
stage_position = contract.index('    "Stage": {')
anchor = '        "deletes": {"type": "array", "items": {"$ref": "#/definitions/Path"}},'
offset = contract.index(anchor, stage_position)+len(anchor)
contract = contract[:offset]+'\n        "workspace": {"$ref": "#/definitions/Sha"},'+contract[offset:]
assert 'workspace' in json.loads(contract)['definitions']['Stage']['properties']
if len(sys.argv)>2:
    sys.stdout.write(implementation if sys.argv[2]=='--source' else contract)
else:
    out = ticket/'🗑️generated/land-stage-generation-dec12.zip'
    with zipfile.ZipFile(out,'x',zipfile.ZIP_DEFLATED) as stage:
        stage.writestr('stage.json',json.dumps({'version':1,'id':'land-stage-generation-dec12','lane':'agent',
            'title':'Bind guarded stage generations to their checkout','bases':bases,'deletes':[]},ensure_ascii=False))
        stage.writestr('tree/'+str(source),implementation)
        stage.writestr('tree/'+str(schema),contract)
    print(hashlib.sha256(out.read_bytes()).hexdigest())
