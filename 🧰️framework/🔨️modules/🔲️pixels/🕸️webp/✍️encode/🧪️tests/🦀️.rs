//! 🧪️ Webp against the neutral fixture and an independent read of the banded file.
use crate::{test_support::check,ImageExportFormat};

#[test]
fn banded_webp_matches_the_neutral_fixture_and_keeps_the_pixels(){
    let image=check(ImageExportFormat::Webp,include_str!("🧫️fixtures/🔣️.json"));
    let start=21*8+1255;
    let value=|index:usize|(0..8).fold(0_u8,|value,bit|{let at=start+index*8+bit;value<<1|(image.file[at/8]>>(at%8)&1)});
    let read:Vec<u8>=(0..(image.width*image.height) as usize).flat_map(|pixel|[1,0,2,3].map(|channel|value(pixel*4+channel))).collect();
    assert_eq!(read,image.pixels);
}
