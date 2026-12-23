//! 🧪️ Tiff against the neutral fixture and an independent read of the banded file.
use crate::{test_support::check,ImageExportFormat};

#[test]
fn banded_tiff_matches_the_neutral_fixture_and_keeps_the_pixels(){
    let image=check(ImageExportFormat::Tiff,include_str!("🧫️fixtures/🔣️.json"));
    assert_eq!(&image.file[18..22],image.width.to_le_bytes().as_slice());
    assert_eq!(&image.file[30..34],image.height.to_le_bytes().as_slice());
    assert_eq!(&image.file[154..],image.pixels.as_slice());
}
