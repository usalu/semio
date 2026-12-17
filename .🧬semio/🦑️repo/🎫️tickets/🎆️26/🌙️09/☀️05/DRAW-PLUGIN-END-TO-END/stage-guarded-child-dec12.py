"""🚸 Project the guarded parent request into its authenticated overlay child."""

import difflib
import hashlib
from pathlib import Path
import sys

ticket = Path(__file__).resolve().parent
path = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts')
data = path.read_bytes()
assert hashlib.sha256(data).hexdigest() == 'f1918f207907a1909c88b760a8424779352d359b86c9fc459008db6ec0793482'
original = data.decode()
source = original if '--stdin' not in sys.argv else sys.stdin.read()
candidate = source

def change(old, new):
    """🎯 Require one unambiguous original body before substituting the guard."""
    global candidate
    assert candidate.count(old) == 1
    candidate = candidate.replace(old, new, 1)

change('/** 📬️ Removes the parent-verified CAD emitter option from the held child request. */\nexport function preparedPlaygroundChildArgumentsV1(argv:readonly string[],hasDemand:boolean):readonly string[]{const child=rootDevPlaygroundPreparedChildV1(argv);if(child===undefined)return [...argv];if(!hasDemand)throw Error("Issued prepared CAD demand required");return child;}',
'''/** 📬️ Projects the exact held parent request for its source-cut channel child. */
export function preparedPlaygroundChildArgumentsV1(argv:readonly string[],hasDemand:boolean):readonly string[]{
 const request=rootDevPlaygroundRequestV1(argv);
 if(request?.guardedStage){
  if(!hasDemand)throw Error("Issued guarded playground demand required");
  const child=["dev","playground",request.variant,request.renderer,request.profile,"--source-cut"];
  if(!rootDevPlaygroundRequestV1(child)?.sourceCut)throw Error("Exact guarded playground child request required");
  return Object.freeze(child);
 }
 const child=rootDevPlaygroundPreparedChildV1(argv);
 if(child===undefined)return [...argv];
 if(!hasDemand)throw Error("Issued prepared CAD demand required");
 return child;
}''')
change(' const owner=cuts.get(cut)!;requireIssuedResourceControlRefinementV1(owner.control,control);\n const original=readOwnedBuildInvocationV1(owner.workspace,invocation,owner.argv);',
       ''' const owner=cuts.get(cut)!;requireIssuedResourceControlRefinementV1(owner.control,control);
 if(rootDevPlaygroundRequestV1(owner.argv)?.guardedStage)throw Error("Guarded playground requires its prepared overlay child");
 const original=readOwnedBuildInvocationV1(owner.workspace,invocation,owner.argv);''')
change(' if(!request?.sourceCut||request.profile!==original.buildMode)throw refuseDevV1("invalid","cut.exact-original-react-playground-source-cut-request");',
       ' if(!request?.sourceCut||request.guardedStage||request.profile!==original.buildMode)throw refuseDevV1("invalid","cut.exact-original-react-playground-source-cut-request");')
change(' if(proof.digest!==frame.cut.sourceDigest)throw refuseDevV1("failed","cut.playground-child-source-proof-changed");',
       ' if(proof.digest!==frame.cut.sourceDigest||(request.sourceCutDigest!==undefined&&request.sourceCutDigest!==frame.cut.sourceDigest))throw refuseDevV1("failed","cut.playground-child-source-proof-changed");')
if '--source' in sys.argv:
    sys.stdout.write(candidate)
else:
    (ticket/'guarded-playground-child-dec12.patch').write_text(''.join(difflib.unified_diff(
        source.splitlines(True),candidate.splitlines(True),fromfile='a/'+str(path),tofile='b/'+str(path))))
