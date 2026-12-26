#!/usr/bin/env python3
"""✂️ The law that ends a turn between a ready frame and its transfer on the edit path: every turn of one prepared edit is
preceded by a turn whose grant moves no byte: cut-law.py --root <tree> [--check]."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index('--root') + 1])
check = '--check' in sys.argv
LAW = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/🧬️mutation-apply/🧪️tests/🦀️.rs'
text = LAW.read_text()
RUN = '        match receiver.run(grant.retained_grant(), |control| owner.advance(grant.maximum_copy_bytes, grant, control)) {\n'
CUT = '''        if STARVE_FIRST.get() {
            let starved = ArtifactStoreOneItemGrant { maximum_copy_bytes: 0, ..grant };
            match receiver.run(starved.retained_grant(), |control| owner.advance(0, starved, control)) {
                Ok(ArtifactStoreOneItemPreparationStep::Progress(_, progress)) => retained += progress.retained_capacity_bytes,
                Ok(ArtifactStoreOneItemPreparationStep::Prepared(..)) => panic!("a turn that moves no byte prepares nothing"),
                Ok(ArtifactStoreOneItemPreparationStep::Blocked) => {}
                Err(error) => panic!("a starved turn refuses instead of yielding: {error:?}"),
            }
        }
'''
TESTS = '''thread_local!{static STARVE_FIRST:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}

#[test]
fn an_edit_cut_between_ready_and_transfer_completes_once_with_the_same_post() {
    let policy = fixture();
    let base = plain_document_json(&policy["base"]);
    for case in policy["cases"].as_array().unwrap() {
        let build = || (document_from_plain(base.clone()), mutation(&case["mutation"]));
        let (post, inverse, turns) = completed(prepare(&build, grant(WIDE, WIDE), None));
        STARVE_FIRST.set(true);
        let cut = prepare(&build, grant(WIDE, WIDE), None);
        STARVE_FIRST.set(false);
        let (cut_post, cut_inverse, cut_turns) = match cut {
            Outcome::Completed { post, inverse, turns, .. } => (post, inverse, turns),
            Outcome::Refused(error) => panic!("{}: the cut edit is refused: {error:?}", case["name"]),
            Outcome::Cancelled => panic!("{}: the cut edit is cancelled", case["name"]),
        };
        assert_eq!((&cut_post, &cut_inverse), (&post, &inverse), "{}: the edit applies exactly once", case["name"]);
        assert!(cut_turns >= turns, "{}", case["name"]);
    }
}

'''
ANCHOR = '#[test]\nfn mutation_apply_prepares_structural_edits_with_ordered_inverse_rows() {'
if 'STARVE_FIRST' in text:
    sys.exit(print('already applied'))
if text.count(RUN) != 1 or text.count(ANCHOR) != 1:
    sys.exit(f'anchors: run {text.count(RUN)}, law {text.count(ANCHOR)}')
if not check:
    LAW.write_text(text.replace(RUN, CUT + RUN).replace(ANCHOR, TESTS + ANCHOR))
print('would add the cut law' if check else 'added the cut law')
