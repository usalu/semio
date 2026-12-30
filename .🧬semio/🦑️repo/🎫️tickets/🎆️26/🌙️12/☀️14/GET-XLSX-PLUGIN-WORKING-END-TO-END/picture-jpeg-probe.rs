#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/picture-raster.rs"]
mod jpeg;
fn main() {
 let bytes=std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
 assert_eq!(jpeg::jpeg_dimensions(&bytes),Some((17,11)));assert_eq!(jpeg::media_type("image/jpeg", &bytes),Some("image/jpeg"));assert_eq!(jpeg::media_type("image/png", &bytes),None);
 let png=std::fs::read(std::env::args().nth(2).unwrap()).unwrap();assert_eq!(jpeg::media_type("image/png",&png),Some("image/png"));assert_eq!(jpeg::media_type("image/jpeg",&png),None);
 let mut invalid=bytes.clone();invalid[0]=0;assert_eq!(jpeg::jpeg_dimensions(&invalid),None);
 let mut truncated=bytes.clone();truncated.pop();assert_eq!(jpeg::jpeg_dimensions(&truncated),None);
 let mut exif=bytes.clone();exif.splice(2..2,[0xff,0xe1,0,10,b'E',b'x',b'i',b'f',0,0,0,0]);assert_eq!(jpeg::jpeg_dimensions(&exif),None);
 let mut icc=bytes.clone();icc.splice(2..2,[0xff,0xe2,0,16,b'I',b'C',b'C',b'_',b'P',b'R',b'O',b'F',b'I',b'L',b'E',0,1,1]);assert_eq!(jpeg::jpeg_dimensions(&icc),None);
 let frame=bytes.windows(2).position(|pair|pair==[0xff,0xc0]).unwrap();
 let mut too_wide=bytes.clone();too_wide[frame+7..frame+9].copy_from_slice(&4097u16.to_be_bytes());assert_eq!(jpeg::jpeg_dimensions(&too_wide),None);
 let mut pixels=bytes.clone();pixels[frame+5..frame+7].copy_from_slice(&2048u16.to_be_bytes());pixels[frame+7..frame+9].copy_from_slice(&2048u16.to_be_bytes());assert_eq!(jpeg::jpeg_dimensions(&pixels),None);
 let mut bad_sampling=bytes.clone();bad_sampling[frame+11]=0;assert_eq!(jpeg::jpeg_dimensions(&bad_sampling),None);
 let mut progressive=bytes.clone();progressive[frame+1]=0xc2;assert_eq!(jpeg::jpeg_dimensions(&progressive),None);
 let mut precision=bytes.clone();precision[frame+4]=12;assert_eq!(jpeg::jpeg_dimensions(&precision),None);
 let mut oversized=bytes.clone();oversized.resize(65537,0);assert_eq!(jpeg::jpeg_dimensions(&oversized),None);
 let mut malformed=bytes.clone();malformed[4]=0;malformed[5]=1;assert_eq!(jpeg::jpeg_dimensions(&malformed),None);
 println!("actual-source JPEG metadata guards passed");
}
