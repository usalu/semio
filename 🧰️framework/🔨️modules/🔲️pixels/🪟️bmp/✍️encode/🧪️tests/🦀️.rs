//! 🧪️ Bmp against the neutral fixture and an independent read of the banded file.
use crate::{test_support::check,ImageExportFormat};

#[test]
fn banded_bmp_matches_the_neutral_fixture_and_keeps_the_pixels(){
    let image=check(ImageExportFormat::Bmp,include_str!("🧫️fixtures/🔣️.json"));
    assert_eq!(&image.file[18..26],[image.width.to_le_bytes(),image.height.wrapping_neg().to_le_bytes()].concat().as_slice());
    let read:Vec<u8>=image.file[122..].chunks_exact(4).flat_map(|pixel|[pixel[2],pixel[1],pixel[0],pixel[3]]).collect();
    assert_eq!(read,image.pixels);
}
