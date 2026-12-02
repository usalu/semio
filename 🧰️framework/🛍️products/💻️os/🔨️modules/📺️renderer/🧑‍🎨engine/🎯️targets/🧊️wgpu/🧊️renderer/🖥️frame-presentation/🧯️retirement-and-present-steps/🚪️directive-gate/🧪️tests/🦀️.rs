//! 🧪️ The completion fence observes the stock after worker retirement.

#[test]
fn post_pump_stock_guards_only_completion() {
    assert!(super::ready(true, 1));
    assert!(!super::ready(true, 0));
    assert!(super::ready(false, 0));
}
