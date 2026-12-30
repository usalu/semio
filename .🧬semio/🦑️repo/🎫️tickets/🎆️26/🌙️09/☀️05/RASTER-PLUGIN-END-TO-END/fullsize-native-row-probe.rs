//! 🧪️ Compares native row and contiguous tile roots on the same upright image.
use semio_framework_pixels_tiles::{EncodeJob, RowEncodeJob, TileBlobs};
use std::collections::BTreeMap;

#[derive(Default)]
struct Blobs(BTreeMap<[u8; 32], Vec<u8>>);
impl TileBlobs for Blobs {
    fn get(&self, hash: &[u8; 32]) -> Option<&[u8]> { self.0.get(hash).map(Vec::as_slice) }
    fn put(&mut self, hash: [u8; 32], bytes: Vec<u8>) { self.0.insert(hash, bytes); }
}
fn main() {
    let (width, height) = (2051u32, 2047u32);
    let mut image = vec![0; width as usize * height as usize * 4];
    for y in 0..height { for x in 0..width {
        let i = ((y * width + x) * 4) as usize;
        image[i..i+4].copy_from_slice(&[(x % 251) as u8, (y % 253) as u8, ((x + y) % 241) as u8, 255]);
    }}
    let mut blobs = Blobs::default();
    let mut rows = RowEncodeJob::new(width, height, 1, 32).unwrap();
    let mut next = 0usize;
    while rows.result().is_none() {
        while rows.wants_row() {
            let at = next * width as usize * 4;
            rows.accept(&image[at..at + width as usize * 4]).unwrap();
            next += 1;
        }
        rows.step(&mut blobs, 64);
    }
    let mut whole = EncodeJob::new(width, height).unwrap();
    while whole.result().is_none() { whole.step(&image, &mut blobs, 64).unwrap(); }
    assert_eq!(rows.result(), whole.result());
    assert_eq!(next, height as usize);
    println!("Native row and contiguous roots match for {} pixels", width * height);
}
