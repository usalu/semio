//! 🧪️ Gif against the neutral fixture and an independent read of the banded file.
use crate::{test_support::check,ImageExportFormat};

#[test]
fn banded_gif_matches_the_neutral_fixture_and_keeps_the_pixels(){
    let image=check(ImageExportFormat::Gif,include_str!("🧫️fixtures/🔣️.json"));
    let expected:Vec<u8>=image.pixels.chunks_exact(4).enumerate().map(|(position,pixel)|super::index(pixel,position%image.width as usize,position/image.width as usize)).collect();
    assert_eq!(indices(&image.file),expected);
}

/// 🔓️ Indices of the only frame, read back through the LZW dictionary.
fn indices(file:&[u8])->Vec<u8>{
    let mut at=13+768+8+10+1;let mut data=Vec::new();
    while file[at]!=0{let length=usize::from(file[at]);data.extend_from_slice(&file[at+1..at+1+length]);at+=1+length;}
    let mut table:Vec<Vec<u8>>=Vec::new();let mut previous:Vec<u8>=Vec::new();let mut output=Vec::new();let mut bit=0;let mut width=9;
    loop{
        let code=(0..width).fold(0_usize,|code,index|code|usize::from(data[(bit+index)/8]>>((bit+index)%8)&1)<<index);bit+=width;
        if code==256{table=(0..=255_u8).map(|value|vec![value]).chain([Vec::new(),Vec::new()]).collect();previous.clear();width=9;continue;}
        if code==257{return output;}
        let entry=if code<table.len(){table[code].clone()}else{let mut entry=previous.clone();entry.push(previous[0]);entry};
        if !previous.is_empty(){let mut grown=previous.clone();grown.push(entry[0]);table.push(grown);if table.len()==1<<width&&width<12{width+=1;}}
        output.extend_from_slice(&entry);previous=entry;
    }
}
