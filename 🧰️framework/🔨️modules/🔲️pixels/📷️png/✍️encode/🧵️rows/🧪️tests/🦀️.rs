//! 🧵️ Banded rows stream into a PNG that decodes to the source pixels within the append bound.
use super::*;

#[test]
fn banded_rows_round_trip_within_the_append_bound(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let multiplier=fixture["multiplier"].as_u64().unwrap() as usize;let divisor=fixture["divisor"].as_u64().unwrap() as usize;
    for case in fixture["cases"].as_array().unwrap(){
        let width=case["width"].as_u64().unwrap() as u32;let height=case["height"].as_u64().unwrap() as u32;let band_rows=case["bandRows"].as_u64().unwrap() as u32;
        let mut state=1_u32;let noise=case["noise"].as_bool().unwrap_or(false);
        let pixels:Vec<u8>=(0..width as usize*height as usize*4).map(|i|if noise{state^=state<<13;state^=state>>17;state^=state<<5;state as u8}else{((i*multiplier+i/divisor)%256) as u8}).collect();
        let stride=width as usize*4;let mut encoder=PngRowEncoder::new(width,height).unwrap();
        let mut page=Vec::with_capacity(PngRowEncoder::MAXIMUM_APPEND_BYTES);let mut bytes=Vec::new();let mut first=0;
        while !encoder.done(){
            let rows=band_rows.min(height-first);let band=&pixels[first as usize*stride..][..rows as usize*stride];
            if encoder.encode(band,first,&mut page).unwrap()==0{first+=rows;continue;}
            assert!(page.len()<=PngRowEncoder::MAXIMUM_APPEND_BYTES);assert_eq!(page.capacity(),PngRowEncoder::MAXIMUM_APPEND_BYTES);
            bytes.extend_from_slice(&page);page.clear();
        }
        let(done,total)=encoder.progress();assert_eq!(done,total);
        if let Some(maximum)=case["maximumBytes"].as_u64(){assert!(bytes.len() as u64<=maximum,"incompressible rows must be stored, not expanded: {}",bytes.len());}
        let decoded=crate::decode_png(&bytes).unwrap();assert_eq!((decoded.width,decoded.height),(width,height));assert_eq!(decoded.pixels,pixels);
        if let Some(path)=std::env::var_os("PNG_ROWS_ORACLE_OUTPUT"){std::fs::write(std::path::Path::new(&path).join(format!("{}.png",case["name"].as_str().unwrap())),&bytes).unwrap();}
    }
}
