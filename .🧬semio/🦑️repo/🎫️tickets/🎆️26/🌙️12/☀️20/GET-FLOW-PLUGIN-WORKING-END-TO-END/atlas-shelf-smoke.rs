#[path = "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔤️typography/🧩️component/📦️shelf-reservation/🦀️.rs"]
mod shelf;
use shelf::{reserve, Shelf};
fn main() {
    let page = Shelf { width: 16, height: 16, x: 1, y: 1, row_height: 0 };
    let first = reserve(page, 4, 5, 1, 20, 256).unwrap();
    assert_eq!((first.x, first.y, first.next.x, first.next.y, first.next.row_height), (1, 1, 7, 1, 5));
    let wrap = reserve(Shelf { x: 12, row_height: 5, ..page }, 4, 5, 1, 20, 256).unwrap();
    assert_eq!((wrap.x, wrap.y, wrap.next.x, wrap.next.y), (1, 8, 7, 8));
    assert!(reserve(Shelf { y: 12, ..page }, 4, 5, 1, 20, 256).is_err());
    assert!(reserve(page, 16, 1, 1, 16, 256).is_err());
    assert!(reserve(Shelf { x: u32::MAX, ..page }, 4, 5, 1, 20, 256).is_err());
    assert!(reserve(page, 4, 5, 1, 19, 256).is_err());
    assert!(reserve(page, 4, 5, 4, 80, 1023).is_err());
    assert_eq!(reserve(page, 0, 0, 1, 0, 256).unwrap().next, page);
}
