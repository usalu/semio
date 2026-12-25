//! 🧪️ Pages against one plain vector.
use super::*;

#[test]
fn paged_samples_behave_like_one_vector() {
    let expected: Vec<u32> = (0..Pages::<u32>::ITEMS as u32 * 2 + 5).collect();
    let mut pages = Pages::<u32>::zeroed(expected.len());
    assert_eq!(pages.demand(), PAGE_BYTES);
    while !pages.grow() {}
    assert_eq!((pages.pages(), pages.demand()), (3, 0));
    assert_eq!(pages.held_bytes(), expected.len() * 4);
    for (at, &value) in expected.iter().enumerate() {
        pages.set(at, value);
    }
    assert_eq!(pages.to_vec(), expected);
    assert_eq!(Pages::from(expected.as_slice()), pages);
    let mut across = [0; 6];
    pages.read(Pages::<u32>::ITEMS as isize - 3, &mut across);
    assert_eq!(across, expected[Pages::<u32>::ITEMS - 3..][..6]);
    pages.read(-2, &mut across);
    assert_eq!(across, [0, 0, 0, 1, 2, 3]);
    assert_eq!(pages.pop_front().map(|page| page.len()), Some(Pages::<u32>::ITEMS));
    assert_eq!(pages.get(Pages::<u32>::ITEMS), Pages::<u32>::ITEMS as u32);
}
