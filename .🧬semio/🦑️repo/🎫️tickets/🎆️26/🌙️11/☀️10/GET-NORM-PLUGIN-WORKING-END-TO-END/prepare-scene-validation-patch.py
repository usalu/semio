"""🔏️ Produce a review patch without writing live product sources."""
from pathlib import Path
from difflib import unified_diff

root = Path('✏️s/🔌️plugins/📕️norm/🎬️structural-scene')
files = {}
def change(path, old, new):
    p = Path(path)
    before, after = files.get(p, (p.read_text(), p.read_text()))
    if old not in after:
        raise ValueError(f'missing anchor in {p}: {old[:90]}')
    files[p] = before, after.replace(old, new, 1)

cache = root/'🎯️projection/🧩️fragment-cache/🦀️.rs'
change(cache, 'use super::scene_builder::Fragment;', 'use super::scene_builder::Fragment;\nuse crate::Violation;')
change(cache, '''    pub fn get_or_build(&mut self, id: &str, key: u64, build: impl FnOnce() -> Fragment) -> Arc<Fragment> {
        if let Some((stored, fragment)) = self.entries.get(id) {
            if *stored == key {
                self.hits += 1;
                return Arc::clone(fragment);
            }
        }
        self.misses += 1;
        let fragment = Arc::new(build());
        self.entries.insert(id.to_owned(), (key, Arc::clone(&fragment)));
        fragment
    }''', '''    pub fn get_or_build_sealed(&mut self, id: &str, key: u64, build: impl FnOnce() -> Fragment) -> Result<Arc<Fragment>, Vec<Violation>> {
        if let Some((stored, fragment)) = self.entries.get(id) {
            if *stored == key {
                self.hits += 1;
                return Ok(Arc::clone(fragment));
            }
        }
        self.misses += 1;
        let fragment = build();
        let violations = fragment.seal_violations();
        if !violations.is_empty() {
            return Err(violations);
        }
        let fragment = Arc::new(fragment);
        self.entries.insert(id.to_owned(), (key, Arc::clone(&fragment)));
        Ok(fragment)
    }''')
entity = root/'🧬️schema/🧩️entities/🦀️.rs'
change(entity, 'use std::collections::BTreeSet;', 'use std::collections::{BTreeMap, BTreeSet};')
change(entity, '/// ✅️ Every law of the entity except that its content hash matches its content; see [`StructuralScene::validate_sealed`].', '/// ✅️ Every law of the entity except that its content hash matches its content.')
change(entity, """impl StructuralScene {
    /// ✅️ [`Validate::validate`] for a scene whose entities were seal-checked when their fragment was built: every other law, without hashing every entity again.
    pub fn validate_sealed(&self) -> Result<(), Vec<Violation>> {
        let mut out = Vec::new();
        self.check_with("$", &mut out, false);
        if out.is_empty() { Ok(()) } else { Err(out) }
    }
}

impl Validate for StructuralScene {
    fn check(&self, path: &str, out: &mut Vec<Violation>) {
        self.check_with(path, out, true);
    }
}

impl StructuralScene {
    fn check_with(&self, path: &str, out: &mut Vec<Violation>, seals: bool) {""", """impl Validate for StructuralScene {
    fn check(&self, path: &str, out: &mut Vec<Violation>) {
        self.check_with(path, out, None);
    }
}

impl StructuralScene {
    /// ✅️ Reuses local checks only for entities identical to a previously fully validated scene.
    pub fn validate_against(&self, previous: Option<&StructuralScene>) -> Result<(), Vec<Violation>> {
        let prior: Option<BTreeMap<&str, &SceneEntity>> = previous.map(|scene| scene.entities.iter().map(|entity| (entity.entity.id.as_str(), entity)).collect());
        let mut out = Vec::new();
        self.check_with("$", &mut out, prior.as_ref());
        if out.is_empty() { Ok(()) } else { Err(out) }
    }

    fn check_with(&self, path: &str, out: &mut Vec<Violation>, prior: Option<&BTreeMap<&str, &SceneEntity>>) {""")
change(entity, """            let at = nth(path, "entities", index);
            entity.check_content(&at, out);
            if seals {
                entity.check_seal(&at, out);
            }""", """            if !prior.is_some_and(|entities| entities.get(entity.entity.id.as_str()).is_some_and(|old| *old == entity)) {
                let at = nth(path, "entities", index);
                entity.check_content(&at, out);
                entity.check_seal(&at, out);
            }""")
builder = root/'🎯️projection/🧱️scene-builder/🦀️.rs'
change(builder, """/// 🎬️ [`assemble_with`] for fragments whose entities were seal-checked when they were built ([`Fragment::seal_violations`]): the validation skips the content hash of every entity, the one law that costs a canonical encoding of the whole scene per pass.
pub fn assemble_sealed_with(fragments: &[Arc<Fragment>], revision: SceneRevision, ctx: &ProjectionContext, finish: impl FnOnce(&mut StructuralScene)) -> Result<StructuralScene, Vec<Violation>> {
    let mut scene = merge(fragments, revision);
    finish(&mut scene);
    apply_visibility(&mut scene, ctx);
    scene.validate_sealed().map(|()| scene)
}""", """/// ✅️ Assembles and checks the finished scene against a previously validated scene.
pub(crate) fn assemble_reusing_validated_with(fragments: &[Arc<Fragment>], revision: SceneRevision, ctx: &ProjectionContext, previous: Option<&StructuralScene>, finish: impl FnOnce(&mut StructuralScene)) -> Result<StructuralScene, Vec<Violation>> {
    let mut scene = merge(fragments, revision);
    finish(&mut scene);
    apply_visibility(&mut scene, ctx);
    scene.validate_against(previous).map(|()| scene)
}""")
proj = root/'🎯️projection/🦀️.rs'
change(proj, 'apply_visibility, assemble, assemble_sealed_with, assemble_with, merge', 'apply_visibility, assemble, assemble_with, merge')
change(proj, '''        let sealed = std::cell::RefCell::new(Vec::<Violation>::new());''', '''        let mut sealed = Vec::<Violation>::new();''')
change(proj, '''            fragments.push(self.cache.get_or_build(&r.id, key, || {''', '''            match self.cache.get_or_build_sealed(&r.id, key, || {''')
change(proj, '''                let fragment = b.into_fragment();
                sealed.borrow_mut().extend(fragment.seal_violations());
                fragment
            }));''', '''                b.into_fragment()
            }) {
                Ok(fragment) => fragments.push(fragment),
                Err(violations) => sealed.extend(violations),
            }''')
change(proj, '''        parts.push(self.cache.get_or_build(GLOBAL, global_key, || {''', '''        match self.cache.get_or_build_sealed(GLOBAL, global_key, || {''')
change(proj, '''            let fragment = b.into_fragment();
            sealed.borrow_mut().extend(fragment.seal_violations());
            fragment
        }));
        let sealed = sealed.into_inner();''', '''            b.into_fragment()
        }) {
            Ok(fragment) => parts.push(fragment),
            Err(violations) => sealed.extend(violations),
        }''')
change(proj, '''        assemble_sealed_with(&parts, SceneRevision { document_seq: ctx.document_seq, report_seq: eval.report_seq }, ctx, |scene| {''', '''        scene_builder::assemble_reusing_validated_with(&parts, SceneRevision { document_seq: ctx.document_seq, report_seq: eval.report_seq }, ctx, self.previous.as_ref(), |scene| {''')
en = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪶️en1999/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/🎞️tracks/🦀️.rs')
change(en, '''            overlay.index = position as u32 + 1;
        }''', '''            let index = position as u32 + 1;
            if overlay.index != index {
                overlay.index = index;
                entity.content_hash = entity.compute_hash();
            }
        }''')
output = Path(__file__).with_name('structural-scene-validation.patch')
with output.open('w') as stream:
    for path, (before, after) in files.items():
        stream.writelines(unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), fromfile=f'a/{path}', tofile=f'b/{path}'))
