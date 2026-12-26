import pathlib,difflib,sys,re
T=pathlib.Path(sys.argv[1]); files={}
R='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/'
P='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/'
def edit(rel,pairs,count=1):
    f=pathlib.Path(rel); old=files[rel][0] if rel in files else f.read_text(encoding='utf-8'); new=f.read_text(encoding='utf-8')
    for a,b,*n in pairs:
        assert new.count(a)==(n[0] if n else 1),(rel[-60:],a[:60],new.count(a)); new=new.replace(a,b)
    f.write_text(new,encoding='utf-8'); files[rel]=(old,new)
# 1 window bodies hand the chosen tool to their surface
edit(R+'🗣️Interpreter/🌉️scene-host-contract/🟦️.ts',[('readTool?: () => ActiveInputReadV1<string | null> }> | null>(null);','readTool?: () => ActiveInputReadV1<string | null>; readChosenTool?: ChosenToolReaderV1 }> | null>(null);'),
 ('/** 🎚️ The shell utility register scoped','/** 🖱️ Reads, at the moment of an input, the utility or tool the user chose last: the shell registers as written by the press,\n * before the program has answered. */\nexport type ChosenToolReaderV1 = () => Readonly<{ value: string | null; generation: number }>;\n\n/** 🎚️ The shell utility register scoped')])
I=R+'🗣️Interpreter/🟦️.tsx'
edit(I,[('windowUtilityId, readWindowUtility, readTool, localDocumentOwner = null,','windowUtilityId, readWindowUtility, readTool, readChosenTool, localDocumentOwner = null,'),
 ('readonly windowUtilityId','readonly readChosenTool?: ChosenToolReaderV1; readonly windowUtilityId'),
 ('read: readWindowUtility, readTool };','read: readWindowUtility, readTool, readChosenTool };')])
s=pathlib.Path(I).read_text(encoding='utf-8')
m=re.search(r'import \{[^}]*\bWindowActiveUtilityContext\b[^}]*\} from "\./🌉️scene-host-contract/🟦️\.ts";',s); assert m
edit(I,[(m.group(0),m.group(0).replace('WindowActiveUtilityContext','WindowActiveUtilityContext, type ChosenToolReaderV1',1))])
W=R+'🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🟦️.tsx'
edit(W,[('export function useModeWindows({ openDocumentSessionsRef,','export function useModeWindows({ chosenTool, openDocumentSessionsRef,'),
 ('windowUtilityId={activeUtilityByWindowId[windowId]}','windowUtilityId={activeUtilityByWindowId[windowId]} readChosenTool={chosenTool?.(windowId)}'),
 ('windowUtilityId={activeUtilityByWindowId[kind.id]}','windowUtilityId={activeUtilityByWindowId[kind.id]} readChosenTool={chosenTool?.(kind.id)}'),
 ('windowUtilityId={activeUtilityByWindowId[instance.id]}','windowUtilityId={activeUtilityByWindowId[instance.id]} readChosenTool={chosenTool?.(instance.id)}')])
edit(W,[('& { readonly spawnedWorkspaceGeneration: number | null }) {','& { readonly spawnedWorkspaceGeneration: number | null } & { readonly chosenTool?: (windowId: string) => ChosenToolReaderV1 }) {')])
edit(W,[('import { windowOwnedDispatchV1 }','import type { ChosenToolReaderV1 } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";\nimport { windowOwnedDispatchV1 }')])
H0=R+'🏛️ShellHost/📋️panel-hosting/🟦️.tsx'
edit(H0,[('useModeWindows({ openDocumentSessionsRef: core.openDocumentSessionsRef,','useModeWindows({ chosenTool, openDocumentSessionsRef: core.openDocumentSessionsRef,')])
s=pathlib.Path(H0).read_text(encoding='utf-8')
i=s.index('  const { modeWindows } = useModeWindows(')
edit(H0,[('  const { modeWindows } = useModeWindows(','  const chosenTool = useMemo(() => chosenToolReadersV1((windowId) => core.utilityRegisterCell(windowId), () => core.toolRegisterRef.current), [core.utilityRegisterCell, core.toolRegisterRef]);\n  const { modeWindows } = useModeWindows(')])
s=pathlib.Path(H0).read_text(encoding='utf-8')
first=s.index('import ')
add='import { chosenToolReadersV1 } from "./🖱️chosen-tool/🟦️.ts";\n'
if 'useMemo' not in s[:i]: add+='import { useMemo } from "../../⚛️react-port/🟦️.ts";\n'
edit(H0,[(s[first:s.index('\n',first)+1],add+s[first:s.index('\n',first)+1])])
C=R+'🏛️ShellHost/📋️panel-hosting/🖱️chosen-tool/🟦️.ts'
pathlib.Path(C).parent.mkdir(parents=True,exist_ok=True)
helper='''/** 🖱️ One reader per window of the tool the user chose last, the same function until a register changes, so a memoised
 * window body renders again exactly then. */
import type { ChosenToolReaderV1 } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";

type Register = { read(): { readonly value: string | null; readonly generation: number } };

export function chosenToolReadersV1(utility: (windowId: string) => Register, tool: () => Register): (windowId: string) => ChosenToolReaderV1 {
  const readers = new Map<string, ChosenToolReaderV1>();
  return (windowId) => {
    const own = utility(windowId).read(), shared = tool().read(), key = `${windowId}:${own.generation}:${shared.generation}`;
    let reader = readers.get(key);
    if (!reader) {
      reader = () => {
        const chosen = utility(windowId).read(), active = tool().read();
        return { value: chosen.value || active.value, generation: chosen.generation + active.generation };
      };
      readers.set(key, reader);
    }
    return reader;
  };
}
'''
pathlib.Path(C).write_text(helper,encoding='utf-8'); files[C]=(None,helper)
# 2 the host and the overlay
H=R+'🖌️Paint2dHost/🟦️.tsx'
edit(H,[('  const readTool = utilityRegister?.surfaceId === node.surfaceId ? utilityRegister.readTool : undefined;\n','  const readTool = utilityRegister?.surfaceId === node.surfaceId ? utilityRegister.readTool : undefined;\n  const readChosenTool = utilityRegister?.surfaceId === node.surfaceId ? utilityRegister.readChosenTool : undefined;\n'),
 ('activeUtility={scene.activeUtility} readUtility={readUtility}','activeUtility={scene.activeUtility} readChosenTool={readChosenTool} readUtility={readUtility}')])
O=R+'🖌️Paint2dHost/✍️editing/🟦️.tsx'
edit(O,[('activeUtility,readUtility,readTool,brushSize,','activeUtility,readChosenTool,readUtility,readTool,brushSize,'),
 ('activeUtility:string;readUtility?','activeUtility:string;readChosenTool?:()=>Readonly<{value:string|null;generation:number}>;readUtility?'),
 ('  const tool=surfaceTools.get(activeUtility)??"layers";','''  /** 🖱️ The tool of the next input: the one the user chose last, not the one the program has echoed back. */
  const chosen=readChosenTool?.();
  const tool=surfaceTools.get(chosen?.value??activeUtility)??"layers";'''),
 ('''        if(!event.ctrlKey&&!event.metaKey&&!event.altKey) {
          if(event.key==="["||event.key==="]"){event.preventDefault();dispatch("setBrushSize",{value:Math.max(1,Math.min(2048,brushSize+(event.key==="["?-1:1)))});}
        }
''','')])
# 3 a command that edits no document is not stale when the document moved
U=P+'🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs'
edit(U,[('        let adopted = mounted.contract.is_some_and(|contract| contract.rebases()) && mounted.canonical_revision == live_revision && mounted.artifact_generation == live_generation;\n','''        let edits_no_document = matches!(mounted.publication.as_ref(), Some(ArtifactToolCompletionValue::Emit(Ok(emit), _)) if !emit.has_artifact_mutations() && emit.child_emits.is_empty() && emit.owned_child_emits.is_empty() && emit.transaction.is_none());
        if edits_no_document && mounted.pending_stream_abort.is_none() && (mounted.artifact_generation != live_generation || mounted.canonical_revision != live_revision) {
            mounted.artifact_generation = live_generation;
            mounted.canonical_revision = live_revision;
            mounted.operation.base_revision = semio_framework_job::RevisionId(u64::from_be_bytes(live_revision[..8].try_into().expect("revision lane width")));
            mounted.operation.generation = semio_framework_job::Generation(live_generation);
        }
        let adopted = mounted.contract.is_some_and(|contract| contract.rebases()) && mounted.canonical_revision == live_revision && mounted.artifact_generation == live_generation;
''')])
(T/'input-order-on-l2n.patch').write_text(''.join(''.join(difflib.unified_diff([] if o is None else o.splitlines(True),n.splitlines(True),'/dev/null' if o is None else 'a/'+r,'b/'+r)) for r,(o,n) in files.items()),encoding='utf-8')
