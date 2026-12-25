"""🚦️ Writes `copy-patches/6.patch`: the frozen copy orders the boot example before the autosave attach, as live does.

`load-race-port.py <live root> <copy root> <scratch>` writes the patch from `scratch/a` to `scratch/b`."""
import pathlib, shutil, subprocess, sys

live, copy, scratch = map(pathlib.Path, sys.argv[1:4])
HOST = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/"
folders, close, uris, brand, shown = (HOST + name for name in ("📎️local-folders/🟦️.tsx", "🗄️shell-uri-documents/🟠️close-document/🟦️.ts", "🗄️shell-uri-documents/🟦️.ts", "📋️panel-hosting/🔶️brand/🟦️.tsx", "🖼️shown-example/🟦️.ts"))

def sub(root, path, old, new):
    file = root / path
    text = file.read_text()
    assert text.count(old) == 1, (str(file), old, text.count(old))
    file.write_text(text.replace(old, new))

READABLE = '''/** 🚦️ Whether a program's identity may be read, which is what attaches its stored copy: not while its boot example still loads. @see ./🧪️tests/💾️autosave/autosave.test.ts */
export function localFolderIdentityReadableV1(pluginId: string, instanceId: number, exampleLoadingProgram: string | null): boolean {
  return exampleLoadingProgram !== `${pluginId}:${instanceId}`;
}

'''
RESTORES = '''/** 🛟️ Whether a program boot has a saved document of this app to restore. A saved document wins over the boot example at
 * every start: an example is opened only when nothing saved is remembered. */
export function localFolderBootRestoresV1(dataDir: string | undefined, bindings: LocalFolderBindings, program: Readonly<{ pluginId: string; appId: string }>): boolean {
  return Boolean(dataDir) && bindings.bindings.some((binding) => binding.pluginId === program.pluginId && binding.appId === program.appId);
}

'''
NAME = "/** 🏷️ The name a person knows a folder by"

for side in ("a", "b"):
    for path in (folders, close, uris, brand):
        target = scratch / side / path
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(copy / path, target)
frozen = scratch / "b"
(frozen / shown).parent.mkdir(parents=True, exist_ok=True)
shutil.copyfile(live / shown, frozen / shown)
sub(frozen, folders, NAME, RESTORES + READABLE + NAME)
sub(frozen, close, "localFolderAutoPersistenceV1, localFolderProgramIdentityV1", "localFolderAutoPersistenceV1, localFolderIdentityReadableV1, localFolderProgramIdentityV1")
sub(frozen, close, "key a remembered folder binding is offered back under. */", "key a remembered folder binding is offered back under. It is not read while the program's boot example still loads, so a\n   * stored document is attached after the example and replaces it, and the example is never written over it. */")
sub(frozen, close, "  const [syncProgramRead, setSyncProgramRead]", "  const [exampleLoadingProgram, setExampleLoadingProgram] = useState<string | null>(null);\n  const [syncProgramRead, setSyncProgramRead]")
sub(frozen, close, "plugin === undefined) return;\n    let live = true;", "plugin === undefined || !localFolderIdentityReadableV1(pluginId, instanceId, exampleLoadingProgram)) return;\n    let live = true;")
sub(frozen, close, "syncTargetProgram?.app.id, loadedPlugins]);", "syncTargetProgram?.app.id, loadedPlugins, exampleLoadingProgram]);")
sub(frozen, close, "browseSyncBackbonePath };", "browseSyncBackbonePath, setExampleLoadingProgram };")
sub(frozen, uris, "browseSyncBackbonePath } = useCloseDocumentState", "browseSyncBackbonePath, setExampleLoadingProgram } = useCloseDocumentState")
sub(frozen, uris, "browseSyncBackbonePath, spawnProgram", "browseSyncBackbonePath, setExampleLoadingProgram, spawnProgram")
sub(frozen, brand, 'import { resolveBootExampleId }', 'import { localFolderBootRestoresV1, readLocalFolderBindingsV1 } from "../../📎️local-folders/🟦️.tsx";\nimport { readShownExampleV1, writeShownExampleV1 } from "../../🖼️shown-example/🟦️.ts";\nimport { resolveBootExampleId }')
sub(frozen, brand, "    brand, navbarTrailingItems,", "    localDataDir, scope, brand, navbarTrailingItems,")
sub(frozen, brand, "    const exampleId = resolveBootExampleId(", '''    if (!locks.exampleId && localFolderBootRestoresV1(localDataDir, readLocalFolderBindingsV1(scope.storage), { pluginId: session.pluginId, appId: session.app.id })) {
      dispatch({ type: "SET_ACTIVE_EXAMPLE_ID", value: readShownExampleV1(scope.storage, session.pluginId, session.app.id, exampleOptions) });
      return Promise.resolve();
    }
    const exampleId = resolveBootExampleId(''')
sub(frozen, brand, "defaults.exampleId,dispatchActiveExample]),useCallback(", "defaults.exampleId,dispatchActiveExample,locks.exampleId,localDataDir,scope.storage,dispatch]),useCallback(")
sub(frozen, brand, "  },[session,refreshUi]));\n", '''  },[session,refreshUi]));

  useEffect(() => {
    if (session && initialExampleReady && !hostMode) writeShownExampleV1(scope.storage, session.pluginId, session.app.id, activeExampleId);
  }, [activeExampleId, initialExampleReady, hostMode, session?.pluginId, session?.app.id, scope.storage]);

  const exampleLoadingProgram = session && !initialExampleReady ? `${session.pluginId}:${session.instanceId}` : null;
  useEffect(() => core.setExampleLoadingProgram(exampleLoadingProgram), [exampleLoadingProgram]);
''')

patch = ""
for path in (folders, close, uris, brand, shown):
    old = scratch / "a" / path
    done = subprocess.run(["diff", "-u", "--label", f"a/{path}" if old.exists() else "/dev/null", "--label", f"b/{path}", str(old) if old.exists() else "/dev/null", str(frozen / path)], capture_output=True, text=True)
    assert done.returncode in (0, 1), done.stderr
    patch += done.stdout
(pathlib.Path(__file__).parent / "copy-patches/6.patch").write_text(patch)
