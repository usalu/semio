#[derive(Clone, Debug, PartialEq)]
enum PdfTextString { Text { text: String } }
#[derive(Clone, Debug, PartialEq)]
enum PdfOp { Save, Restore, Image, BeginText, EndText, SetFont { name: String, size: f64 }, SetCharSpacing { spacing: f64 }, SetWordSpacing { spacing: f64 }, SetHorizontalScale { scale: f64 }, SetTextRise { rise: f64 }, SetTextRenderingMode { mode: u32 }, SetTextMatrix { matrix: [f64; 6] }, ShowText { text: PdfTextString } }
struct PdfPage { content: Vec<PdfOp> }
type Fault = String;
fn fault<T: Into<String>>(s: T) -> Fault { s.into() }
include!("ocr-isolated-extracted.rs");

#[derive(Clone)]
struct Word { text: String, matrix: [f64; 6], size: f64 }
fn narrow_winansi(text: &str) -> Option<Vec<u8>> {
    text.chars().map(|c| match c { ' '..='~' => Some(c as u8), 'Ü' => Some(0xdc), 'ö' => Some(0xf6), 'ß' => Some(0xdf), _ => None }).collect()
}
fn draft(page: &PdfPage, revision: &[u8;32], current: &[u8;32], font: &str, existing: &[&str], words: &[Word]) -> Result<Vec<PdfOp>, Fault> {
    if revision != current { return Err(fault("stale-revision")); }
    if font.is_empty() || existing.contains(&font) || words.is_empty() { return Err(fault("font-or-words")); }
    let mut in_text = false;
    for op in &page.content {
        match op {
            PdfOp::BeginText if !in_text => in_text=true,
            PdfOp::EndText if in_text => in_text=false,
            PdfOp::BeginText | PdfOp::EndText => return Err(fault("unbalanced-text")),
            PdfOp::ShowText { .. } => return Err(fault("existing-text")),
            _ => {}
        }
    }
    if in_text { return Err(fault("unbalanced-text")); }
    for w in words {
        if w.text.is_empty() || narrow_winansi(&w.text).is_none() || !w.size.is_finite() || w.size<=0.0 || w.matrix.iter().any(|v|!v.is_finite()) { return Err(fault("invalid-word")); }
        let [a,b,c,d,_,_]=w.matrix; if (a*d-b*c).abs() <= f64::EPSILON { return Err(fault("degenerate-matrix")); }
    }
    let mut content=isolated_page_content(page)?;
    content.extend([PdfOp::Save, PdfOp::BeginText, PdfOp::SetFont { name: font.into(), size: words[0].size }, PdfOp::SetCharSpacing { spacing:0.0 }, PdfOp::SetWordSpacing { spacing:0.0 }, PdfOp::SetHorizontalScale { scale:100.0 }, PdfOp::SetTextRise { rise:0.0 }, PdfOp::SetTextRenderingMode { mode:3 }]);
    for w in words { content.push(PdfOp::SetFont { name:font.into(), size:w.size }); content.push(PdfOp::SetTextMatrix { matrix:w.matrix }); content.push(PdfOp::ShowText { text:PdfTextString::Text { text:w.text.clone() } }); }
    content.extend([PdfOp::EndText, PdfOp::Restore]); Ok(content)
}
#[cfg(test)]
mod tests {
 use super::*;
 fn word(s:&str)->Word { Word{text:s.into(),size:12.0,matrix:[1.0,0.0,0.0,1.0,12.0,24.0]} }
 #[test] fn image_state_and_unicode_subset() {
  let page=PdfPage{content:vec![PdfOp::SetTextRenderingMode{mode:2},PdfOp::Image]};
  let out=draft(&page,&[4;32],&[4;32],"OCR1",&["F1"],&[word("Hello"),word("Über Größe 42")]).unwrap();
  assert_eq!(narrow_winansi("Über Größe 42").unwrap(),[0xdc,0x62,0x65,0x72,0x20,0x47,0x72,0xf6,0xdf,0x65,0x20,0x34,0x32]);
  let mut mode=0;let mut stack=Vec::new();let mut shown=Vec::new();
  for op in &out { match op {PdfOp::Save=>stack.push(mode), PdfOp::Restore=>mode=stack.pop().unwrap(), PdfOp::SetTextRenderingMode{mode:m}=>mode=*m, PdfOp::ShowText{text:PdfTextString::Text{text}}=>shown.push((mode,text.clone())),_=>{}} }
  assert!(stack.is_empty());assert_eq!(mode,0);assert_eq!(shown.iter().map(|x|x.0).collect::<Vec<_>>(),[3,3]);assert_eq!(page.content.len(),2);
 }
 #[test] fn rejection_is_prepublication() {
  let page=PdfPage{content:vec![PdfOp::Image]};let w=word("Hello");
  assert!(draft(&page,&[1;32],&[2;32],"OCR1",&[],&[w.clone()]).is_err());
  assert!(draft(&page,&[1;32],&[1;32],"OCR1",&["OCR1"],&[w]).is_err());
  assert!(draft(&page,&[1;32],&[1;32],"OCR1",&[],&[word("漢")]).is_err());
  assert!(draft(&PdfPage{content:vec![PdfOp::Restore]},&[1;32],&[1;32],"OCR1",&[],&[word("Hi")]).is_err());
 }
}
