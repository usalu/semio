#[path = "../🦀️.rs"]
mod sink;

use sink::{ByteSink, SliceWindow, VecPage};

#[test]
fn logical_page_limit_is_independent_of_physical_capacity() {
    let mut page = Vec::with_capacity(64);
    page.push(9);
    let capacity = page.capacity();
    {
        let mut sink = VecPage::new(&mut page, 3).unwrap();
        assert_eq!(sink.remaining(), 2);
        assert!(sink.push(1));
        assert!(sink.push(2));
        assert_eq!(sink.remaining(), 0);
        assert!(!sink.push(3));
    }
    assert_eq!(page, [9, 1, 2]);
    assert_eq!(page.capacity(), capacity);
    assert!(VecPage::new(&mut page, 2).is_err());
}

#[test]
fn slice_adapter_stops_at_its_bound() {
    let mut bytes = [0; 2];
    {
        let mut sink = SliceWindow::new(&mut bytes);
        assert!(sink.push(4));
        assert!(sink.push(5));
        assert!(!sink.push(6));
    }
    assert_eq!(bytes, [4, 5]);
}
