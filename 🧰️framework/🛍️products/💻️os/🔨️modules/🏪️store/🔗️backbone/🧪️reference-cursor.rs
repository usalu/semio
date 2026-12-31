use super::*;
use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};

#[test]
fn reference_tokens_validate_order_and_exact_extents() {
    const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
    let zero = "0".repeat(64);
    let one = "1".repeat(64);
    for (line, expected) in [
        (format!("{zero}:1b,{one}:2b"), true),
        (format!("{zero}:1x2,{zero}:1b"), true),
        (format!("{zero}:1b,{zero}:1x2"), false),
        (format!("{zero}:2b,{zero}:10b"), true),
        (format!("{zero}:1073741825b"), false),
        (format!("{one}:2b,{zero}:1b"), false),
        (format!("{zero}:1b,{zero}:1b"), false),
        (format!("{zero}:01b"), false),
        (String::new(), false),
        (format!("{zero}:1b,"), false),
    ] {
        let mut cursor = ReferenceCursor::default();
        let mut failed = false;
        for _ in 0..100 {
            if cursor.finished { break; }
            let turn = AuthoringWallet::new(GRANT, 512).run_invoked(GRANT, 512, |outer| {
                let mut effect = outer.reborrow(GRANT, 512).unwrap();
                cursor.step(&line, &mut effect)
            }).unwrap().unwrap().output;
            if turn.is_err() { failed = true; break; }
        }
        assert_eq!(!failed && cursor.finished, expected, "{line}");
    }
}
