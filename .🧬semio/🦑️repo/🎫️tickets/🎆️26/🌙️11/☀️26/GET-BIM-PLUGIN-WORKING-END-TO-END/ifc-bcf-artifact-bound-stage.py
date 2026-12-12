from pathlib import Path
import contextlib, difflib, hashlib, io, json, runpy

T = Path(__file__).parent
G = T / '🗑️generated'
with contextlib.redirect_stdout(io.StringIO()):
    d = runpy.run_path(str(T / 'ifc-bcf-candidate-owner-stage.py'))
changes, r = d['changes'], d['r']
b = Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💬️bcf/🦀️.rs')
m, viewer = r / '🦀️.rs', r / '🧪️tests/🔭️schema4/🦀️.rs'
unit, io_path = b.parent / '🧪️tests/🔬️unit/🦀️.rs', b.parent.parent / '🦀️.rs'
editor = Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🦀️.rs')

def replace(path, old, new):
    text = changes[path]
    if text.count(old) != 1: raise ValueError(f'{path}: unexpected anchor {old[:80]}')
    changes[path] = text.replace(old, new, 1)

s = changes[b]
start = s.index('/// 🧭️ Resolves only identities')
end = s.index('/// 💬️ The BCF 2.1 container bytes', start)
helpers = s[start:end]
changes[b] = s[:start] + s[end:]
start = changes[b].index('/// 🔎️ The resolver of IFC GlobalIds')
end = changes[b].index('//#endregion 🔖️Import', start)
changes[b] = changes[b][:start] + changes[b][end:]
anchor = '    pub fn notes(&self) -> &[String] { &self.notes }\n}'
replace(m, anchor, '    pub fn notes(&self) -> &[String] { &self.notes }\n' + (T / 'ifc-bcf-artifact-methods.rs').read_text() + '}')
replace(m, 'pub fn finish_artifact(mut export:', 'fn finish_artifact(mut export:')
replace(editor, 'semio_s_artifact_bim_model_io::standards::v1::subsets::any::io::bcf::export_bcf_with_registry(model, artifact.authored_guids())', 'artifact.export_bcf(model)')
replace(io_path, 'bcf::export_bcf_with_registry(model, artifact.authored_guids()).map_err(invalid)?', 'artifact.export_bcf(model).map_err(invalid)?')
replace(io_path, 'bcf::export_bcf_with_registry(model, artifact.authored_guids())', 'artifact.export_bcf(model)')
replace(io_path, '    let resolve = bcf::resolver_for_registry(artifact.authored_guids())?;\n    bcf::import_bcf(bytes, &resolve)', '    artifact.import_bcf(bytes)')
replace(unit, 'use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::{export_bcf_with_registry, resolver_for_registry};', helpers.replace('pub fn ', 'fn ') + '\nuse semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::write_document;')
replace(viewer, 'use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::{export_bcf_with_registry, read_document, resolver_for_registry};', 'use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::read_document;')
replace(viewer, 'let bytes = export_bcf_with_registry(&model, registry).expect("BCF export");', 'let bytes = artifact.export_bcf(&model).expect("BCF export");')
old = '''        assert_eq!(resolver_for_registry(registry).expect("resolver")(&selection[0]), Some(id.to_string()));
        let mut missing = (*registry).clone();
        missing.remove(id);
        assert!(export_bcf_with_registry(&model, &missing).is_err());
        let mut duplicate = (*registry).clone();
        duplicate.insert("different-id".into(), products[0].clone());
        assert!(export_bcf_with_registry(&model, &duplicate).is_err());'''
new = '''        let imported = artifact.import_bcf(&bytes).expect("BCF import");
        assert!(imported.notes.is_empty());
        assert!(imported.issues.values().any(|issue| issue.elements == [id.to_string()]));
        let mut missing = model.clone();
        let mut issue = missing.issues["identity-issue"].clone();
        issue.elements = vec!["missing-product".into()];
        missing.issues.cold_insert("identity-issue".into(), issue);
        assert!(artifact.export_bcf(&missing).is_err());'''
replace(viewer, old, new)
replace(viewer, 'let bcf = semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::export_bcf_with_registry(&with_issue, artifact.authored_guids()).expect("BCF for storey");', 'let bcf = artifact.export_bcf(&with_issue).expect("BCF for storey");')
replace(viewer, '        let resolve = semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::resolver_for_registry(artifact.authored_guids()).expect("registry");\n        assert_eq!(resolve(storey), Some("st-ground".to_string()));', '        let imported = artifact.import_bcf(&bcf).expect("BCF storey import");\n        assert!(imported.issues.values().any(|issue| issue.elements.contains(&"st-ground".to_string())));')
sha = lambda data: hashlib.sha256(data).hexdigest()
patch, hashes = [], {}
for path, after in changes.items():
    before = path.read_text()
    hashes[str(path)] = {'pre': sha(before.encode()), 'post': sha(after.encode())}
    patch.extend(difflib.unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), fromfile='a/'+str(path), tofile='b/'+str(path)))
release = (G / 'ifc-bcf-ordinary-release.patch').read_bytes()
pos = release.rfind(b'diff --git a/')
if pos < 0 or b'GIT binary patch' not in release[pos:]: raise ValueError('binary delta missing')
output = ''.join(patch).encode() + release[pos:]
(G / 'ifc-bcf-artifact-bound.patch').write_bytes(output)
(G / 'ifc-bcf-artifact-bound-hashes.json').write_text(json.dumps(hashes, ensure_ascii=False, indent=2)+'\n')
print(json.dumps({'files': len(changes), 'sha256': sha(output)}, ensure_ascii=False))
