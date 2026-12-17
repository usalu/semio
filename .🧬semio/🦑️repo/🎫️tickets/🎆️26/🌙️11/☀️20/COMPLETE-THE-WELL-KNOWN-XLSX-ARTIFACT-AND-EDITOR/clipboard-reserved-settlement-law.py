from pathlib import Path
import hashlib,json
T=Path(__file__).parent; p=T/'🗑️generated'/'reserved-erased-resume'; m=json.loads((p/'inputs.json').read_text())
for key,item in m.items():
 assert hashlib.sha256(Path(item['path']).read_bytes()).hexdigest()==item['base'], key
 assert hashlib.sha256((p/(key+'.rs')).read_bytes()).hexdigest()==item['candidate'],key
s=(p/'reserved.rs').read_text();i=s.index('pub fn resume_reserved_work');j=s.index('impl<A:ArtifactApp,W:ArtifactReservedWork<A>> ArtifactReservedRequestJob',i);resume=s[i:j]
assert resume.index('original_reserved_construction(cx)?')<resume.index('construction.terminal_is_empty()')<resume.index('admit_original_construction_settled')
assert 'source.is_some()' in resume and 'cannot reconstruct a retained candidate' in resume
editor=(p/'editor.rs').read_text();i=editor.index('fn build_reserved_tool_job');j=editor.index('fn build_original_picker_job',i);route=editor[i:j]
assert route.index('resume_reserved_work')<route.index('NaturalPaged')<route.index('E::build_reserved_tool_job')
trait=(p/'editor-trait.rs').read_text();i=trait.index('fn build_reserved_tool_job');j=trait.index('fn build_original_picker_job',i);route=trait[i:j]
assert route.index('resume_reserved_work')<route.index('admit_reserved_work')
print(json.dumps({'exact_preimages':'ok','settlement_order':'ok','erased_before_route':'ok'}))
