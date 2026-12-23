//! 🧪️ Shared driver of the format tests: the golden file of the neutral fixture, band independence, and the banded image; `EXPORT_ROWS_ORACLE_OUTPUT` keeps the banded files for the `sharp` checks.
use crate::{ImageExportFormat,ImageRowEncoder};

pub(crate) struct Banded{pub width:u32,pub height:u32,pub pixels:Vec<u8>,pub file:Vec<u8>}

pub(crate) fn drive(format:ImageExportFormat,pixels:&[u8],width:u32,height:u32,band_rows:u32)->Vec<u8>{
    let mut encoder=ImageRowEncoder::new(format,width,height).unwrap();
    let mut output=Vec::new();let mut page=Vec::with_capacity(ImageRowEncoder::MAXIMUM_APPEND_BYTES);let mut first=0;
    while !encoder.done(){
        let end=(first+band_rows).min(height);
        let band=&pixels[(first*width*4) as usize..(end*width*4) as usize];
        if encoder.encode(band,first,&mut page).unwrap()==0{first=end;}
        assert_eq!(page.capacity(),ImageRowEncoder::MAXIMUM_APPEND_BYTES);
        output.extend_from_slice(&page);page.clear();
    }
    output
}

/// ⚖️ Holds the golden file and returns the banded image with its file.
pub(crate) fn check(format:ImageExportFormat,fixture:&str)->Banded{
    let fixture:serde_json::Value=serde_json::from_str(fixture).unwrap();
    let number=|value:&serde_json::Value|value.as_u64().unwrap() as u32;
    let golden=&fixture["golden"];
    let pixels:Vec<u8>=serde_json::from_value(golden["pixels"].clone()).unwrap();
    let(width,height)=(number(&golden["width"]),number(&golden["height"]));
    let hex:String=drive(format,&pixels,width,height,height).iter().map(|byte|format!("{byte:02x}")).collect();
    assert_eq!(hex,golden["fileHex"].as_str().unwrap());
    let banded=&fixture["banded"];
    let(width,height,band_rows)=(number(&banded["width"]),number(&banded["height"]),number(&banded["bandRows"]));
    let pixels:Vec<u8>=(0..(width*height*4) as usize).map(|index|((index*37+index/5)%256) as u8).collect();
    let file=drive(format,&pixels,width,height,band_rows);
    if let Some(bytes)=format.file_bytes(width,height){
        assert_eq!(file.len() as u64,bytes);
        assert_eq!(file,drive(format,&pixels,width,height,1),"band size must not change the file");
    }
    if let Some(directory)=std::env::var_os("EXPORT_ROWS_ORACLE_OUTPUT"){std::fs::write(std::path::Path::new(&directory).join(format.filename()),&file).unwrap();}
    Banded{width,height,pixels,file}
}

#[test]
fn writers_refuse_bad_extents_and_undrained_pages(){
    for format in[ImageExportFormat::Bmp,ImageExportFormat::Tiff,ImageExportFormat::Gif,ImageExportFormat::Webp]{
        assert!(ImageRowEncoder::new(format,0,1).is_err());
        assert!(ImageRowEncoder::new(format,1,crate::MAXIMUM_SIDE+1).is_err());
        assert!(ImageRowEncoder::new(format,1,1).unwrap().encode(&[0;4],0,&mut Vec::new()).is_err());
    }
}
