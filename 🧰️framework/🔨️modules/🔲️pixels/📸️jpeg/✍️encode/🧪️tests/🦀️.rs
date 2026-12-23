//! 🧪️ Banded JPEG against the neutral fixture, decoded by the owned decoder; `JPEG_ROWS_ORACLE_OUTPUT` keeps the files for the `sharp` check.
use super::JpegRowEncoder;
use crate::image_decoding::{decode_encoded_blocking,EncodedDecodeLimits};

fn source(width:u32,height:u32)->Vec<u8>{
    let mut pixels=Vec::new();
    for y in 0..height{for x in 0..width{pixels.extend_from_slice(&[(x*255/(width-1).max(1)) as u8,(y*255/(height-1).max(1)) as u8,((x+y)*2) as u8,if x<width.div_ceil(3){255}else if x<2*width.div_ceil(3){128}else{0}]);}}
    pixels
}

fn encode(pixels:&[u8],width:u32,height:u32,quality:u8,background:[u8;3],band_rows:u32)->Vec<u8>{
    let mut encoder=JpegRowEncoder::new(width,height,quality,background).unwrap();
    let mut output=Vec::new();let mut page=Vec::with_capacity(JpegRowEncoder::MAXIMUM_APPEND_BYTES);let mut first=0;
    while !encoder.done(){
        let end=(first+band_rows).min(height);
        let band=&pixels[(first*width*4) as usize..(end*width*4) as usize];
        if encoder.encode(band,first,&mut page).unwrap()==0{first=end;}
        assert_eq!(page.capacity(),JpegRowEncoder::MAXIMUM_APPEND_BYTES);
        output.append(&mut page);page.reserve_exact(JpegRowEncoder::MAXIMUM_APPEND_BYTES);
    }
    output
}

#[test]
fn banded_jpeg_flattens_alpha_and_stays_within_the_neutral_error_bounds(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let band_rows=fixture["bandRows"].as_u64().unwrap() as u32;
    for case in fixture["cases"].as_array().unwrap(){
        let(width,height)=(case["width"].as_u64().unwrap() as u32,case["height"].as_u64().unwrap() as u32);
        let background:[u8;3]=core::array::from_fn(|index|case["background"][index].as_u64().unwrap() as u8);
        let pixels=source(width,height);
        let bytes=encode(&pixels,width,height,case["quality"].as_u64().unwrap() as u8,background,band_rows);
        assert_eq!(bytes,encode(&pixels,width,height,case["quality"].as_u64().unwrap() as u8,background,8),"band size must not change the file");
        if let Some(directory)=std::env::var_os("JPEG_ROWS_ORACLE_OUTPUT"){std::fs::write(std::path::Path::new(&directory).join(format!("{}.jpg",case["name"].as_str().unwrap())),&bytes).unwrap();}
        let decoded=decode_encoded_blocking(bytes,EncodedDecodeLimits{max_source_bytes:1<<22,max_pixels:1<<20},&||false).unwrap().image;
        assert_eq!((decoded.width,decoded.height),(width,height));
        let total:u64=pixels.chunks_exact(4).zip(decoded.pixels.chunks_exact(4)).map(|(from,to)|(0..3).map(|channel|{let flat=(u32::from(from[channel])*u32::from(from[3])+u32::from(background[channel])*(255-u32::from(from[3]))+127)/255;u64::from(flat.abs_diff(u32::from(to[channel])))}).sum::<u64>()).sum();
        let mean=total as f64/f64::from(width*height*3);
        assert!(mean<=case["maximumMeanError"].as_f64().unwrap(),"{}: mean error {mean}",case["name"]);
    }
}

#[test]
fn banded_jpeg_refuses_bad_settings_and_misaligned_bands(){
    assert!(JpegRowEncoder::new(0,1,90,[0;3]).is_err());
    assert!(JpegRowEncoder::new(1,1,0,[0;3]).is_err());
    assert!(JpegRowEncoder::new(1,1,101,[0;3]).is_err());
    let mut encoder=JpegRowEncoder::new(8,16,90,[0;3]).unwrap();
    let mut page=Vec::with_capacity(JpegRowEncoder::MAXIMUM_APPEND_BYTES);
    assert!(encoder.encode(&[0;8*4*9],0,&mut page).is_err());
    assert!(encoder.encode(&[0;8*4*8],0,&mut Vec::new()).is_err());
}
