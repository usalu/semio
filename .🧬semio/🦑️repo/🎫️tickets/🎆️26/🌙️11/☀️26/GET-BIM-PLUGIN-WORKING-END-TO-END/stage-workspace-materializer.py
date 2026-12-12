from pathlib import Path
import difflib
root=Path.cwd()
ticket=Path(__file__).parent
path=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs')
before=(root/path).read_text()
old='''        if kind == "script" { super::unit_plan::configure_typescript(&mut command,&executable); }
        if kind == "build" {
            configure_build_executable(&mut command, &executable);
            super::source_materialization::configure(&mut command, &executable);'''
new='''        if kind == "script" { super::unit_plan::configure_typescript(&mut command,&executable); }
        configure_source_materializer(&mut command, &executable, kind);
        if kind == "build" {'''
if before.count(old)!=1:raise ValueError('Native route preimage mismatch')
after=before.replace(old,new,1)
needle='pub(crate) fn configure_build_executable(command: &mut Command, executable: &Path) {'
addition='''fn configure_source_materializer(command: &mut Command, executable: &Path, kind: &str) {
    if kind == "workspace" || kind == "build" {
        configure_build_executable(command, executable);
        super::source_materialization::configure(command, executable);
    }
}

'''
if after.count(needle)!=1:raise ValueError('Native helper preimage mismatch')
after=after.replace(needle,addition+needle,1)
(ticket/'workspace-materializer-projection.patch').write_text(''.join(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile='a/'+str(path),tofile='b/'+str(path))))
print('Staged workspace materializer projection; production unchanged.')

