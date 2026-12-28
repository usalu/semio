//! 📑️ Choosing and placing the pages of a PDF: the typed page range, the grid, the list's keyboard rules and its texts; twin of `🟦️.ts`.
use std::collections::BTreeSet;
use semio_ui_locale::LocalizedLabel;

/// 🔢️ Most pages one import takes.
pub const PDF_PAGES_CHOSEN:usize=64;
pub const PDF_PAGE_GAP:f64=24.0;
const COLUMNS:usize=8;
const ONE_ROW:usize=4;
const PAGE_LIMIT:usize=1_000_000;

/// 🚫️ Why typed pages are refused.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PdfPagesRefusal {Empty,Syntax,Zero,OutOfRange,Reversed,TooMany}
impl PdfPagesRefusal {
    pub fn code(self)->&'static str {
        match self {Self::Empty=>"drawing.import.pdf-pages-empty",Self::Syntax=>"drawing.import.pdf-pages-syntax",Self::Zero=>"drawing.import.pdf-pages-zero",Self::OutOfRange=>"drawing.import.pdf-page-out-of-range",Self::Reversed=>"drawing.import.pdf-pages-reversed",Self::TooMany=>"drawing.import.pdf-pages-too-many"}
    }
    pub fn label(self)->LocalizedLabel {
        let (en,de)=match self {
            Self::Empty=>("Type page numbers, for example 1-3, 5, or all.","Gib Seitenzahlen ein, zum Beispiel 1-3, 5, oder all."),
            Self::Syntax=>("Write pages like 1-3, 5, or all.","Schreibe Seiten wie 1-3, 5, oder all."),
            Self::Zero=>("Page numbers start at 1.","Seitenzahlen beginnen bei 1."),
            Self::OutOfRange=>("The PDF has no page with that number.","Die PDF-Datei hat keine Seite mit dieser Nummer."),
            Self::Reversed=>("A range starts with its smaller number.","Ein Bereich beginnt mit der kleineren Zahl."),
            Self::TooMany=>("At most 64 pages can be imported at once.","Höchstens 64 Seiten lassen sich auf einmal importieren."),
        };
        LocalizedLabel::native(en,de)
    }
}

fn number(word:&str,count:usize)->Result<usize,PdfPagesRefusal> {
    let word=word.trim();
    if word.is_empty() || !word.bytes().all(|byte|byte.is_ascii_digit()) {return Err(PdfPagesRefusal::Syntax);}
    let value=word.parse::<usize>().map_err(|_|PdfPagesRefusal::OutOfRange)?;
    if value==0 {return Err(PdfPagesRefusal::Zero);}
    if value>count {return Err(PdfPagesRefusal::OutOfRange);}
    Ok(value)
}

/// 🔎️ Reads `1-3, 5` or `all` against a document of `count` pages: ascending, each once.
pub fn parse_pages(text:&str,count:usize)->Result<Vec<usize>,PdfPagesRefusal> {
    let text=text.trim();
    if text.eq_ignore_ascii_case("all") || text=="*" {
        if count>PDF_PAGES_CHOSEN {return Err(PdfPagesRefusal::TooMany);}
        return if count==0 {Err(PdfPagesRefusal::OutOfRange)} else {Ok((1..=count).collect())};
    }
    let mut pages=BTreeSet::new();
    for part in text.split([',',';']).map(str::trim).filter(|part|!part.is_empty()) {
        let (first,last)=match part.split_once(['-','–']) {
            Some((first,last))=>(number(first,count)?,number(last,count)?),
            None=>{let page=number(part,count)?;(page,page)}
        };
        if last<first {return Err(PdfPagesRefusal::Reversed);}
        if last-first>=PDF_PAGES_CHOSEN {return Err(PdfPagesRefusal::TooMany);}
        pages.extend(first..=last);
        if pages.len()>PDF_PAGES_CHOSEN {return Err(PdfPagesRefusal::TooMany);}
    }
    if pages.is_empty() {return Err(PdfPagesRefusal::Empty);}
    Ok(pages.into_iter().collect())
}

/// ☑️ The pages one file of a gesture gives: the typed ones when it is the only file, else its first.
pub fn chosen_pages(pages:Option<&str>,count:usize,files:usize)->Result<Vec<usize>,PdfPagesRefusal> {
    match pages.filter(|text|files==1 && !text.trim().is_empty()) {
        Some(text)=>parse_pages(text,count),
        None if count==0=>Err(PdfPagesRefusal::OutOfRange),
        None=>Ok(vec![1]),
    }
}
/// 🧐️ Refuses a typed range before a file is read, as far as it can be told without the page count.
pub fn check_pages(text:&str)->Result<(),PdfPagesRefusal> {
    let text=text.trim();
    if text.is_empty() || text.eq_ignore_ascii_case("all") || text=="*" {return Ok(());}
    parse_pages(text,PAGE_LIMIT).map(drop)
}
/// 🍂️ What to say when a file of `count` pages gave only its first because none were named.
pub fn default_page_sentences(count:usize)->Vec<(String,String)> {
    if count<2 {return Vec::new();}
    let left=if count==2 {("Page 2 was left out.".to_owned(),"Seite 2 wurde ausgelassen.".to_owned())} else {(format!("Pages 2-{count} were left out."),format!("Die Seiten 2-{count} wurden ausgelassen."))};
    let example=if count==2 {"1-2"} else {"1-3"};
    vec![
        (format!("Imported page 1 of {count}."),format!("Seite 1 von {count} importiert.")),left,
        (format!("To choose pages, run Import PDF with Pages, for example {example} or all."),format!("Zum Auswählen „PDF importieren“ mit Seiten ausführen, zum Beispiel {example} oder all.")),
    ]
}
/// 🧭️ How to choose pages when several files came in together.
pub fn one_file_hint()->(String,String) {
    ("To choose pages, run Import PDF with Pages for one file, for example 1-3 or all.".to_owned(),"Zum Auswählen „PDF importieren“ mit Seiten für eine einzelne Datei ausführen, zum Beispiel 1-3 oder all.".to_owned())
}

/// ✍️ Ascending pages as the shortest typed text.
pub fn format_pages(pages:&[usize])->String {
    let mut parts=Vec::new();
    let mut at=0;
    while at<pages.len() {
        let mut end=at;
        while end+1<pages.len() && pages[end+1]==pages[end]+1 {end+=1;}
        parts.push(if end==at {pages[at].to_string()} else {format!("{}-{}",pages[at],pages[end])});
        at=end+1;
    }
    parts.join(", ")
}

/// 🧮️ Top left corners of pages placed side by side in order: one row up to four, else a near square of at most eight columns; the block centred on `centre`, else at the origin.
pub fn page_grid(sizes:&[[f64;2]],centre:Option<[f64;2]>)->Vec<[f64;2]> {
    let count=sizes.len();
    let columns=if count<=ONE_ROW {count} else {((count as f64).sqrt().ceil() as usize).min(COLUMNS)};
    let mut corners=Vec::with_capacity(count);
    let (mut width,mut y)=(0.0_f64,0.0);
    for row in sizes.chunks(columns.max(1)) {
        let mut x=0.0;
        for size in row {corners.push([x,y]);x+=size[0]+PDF_PAGE_GAP;}
        width=width.max(x-PDF_PAGE_GAP);
        y+=row.iter().fold(0.0_f64,|height,size|height.max(size[1]))+PDF_PAGE_GAP;
    }
    if let Some([cx,cy])=centre {
        let (dx,dy)=(cx-width/2.0,cy-(y-PDF_PAGE_GAP)/2.0);
        for corner in &mut corners {corner[0]+=dx;corner[1]+=dy;}
    }
    corners
}

/// ⌨️ What a key does in the page list.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PdfChoiceKey {Previous,Next,First,Last,Toggle,All,Confirm,Cancel}
/// 🏁️ How the list is left.
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum PdfChoiceOutcome {Confirmed(Vec<usize>),Cancelled}
/// ⌨️ The browser's key name and whether Ctrl or Cmd is held.
pub fn choice_key(name:&str,command:bool)->Option<PdfChoiceKey> {
    Some(match (name,command) {
        ("ArrowUp",false)=>PdfChoiceKey::Previous,("ArrowDown",false)=>PdfChoiceKey::Next,("Home",false)=>PdfChoiceKey::First,("End",false)=>PdfChoiceKey::Last,
        (" ",false)=>PdfChoiceKey::Toggle,("a"|"A",true)=>PdfChoiceKey::All,("Enter",false)=>PdfChoiceKey::Confirm,("Escape",false)=>PdfChoiceKey::Cancel,
        _=>return None,
    })
}

/// ☑️ The page list: a focused row and the chosen pages; the first page is chosen at the start.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct PdfPageChoice {pub count:usize,pub focus:usize,pub chosen:BTreeSet<usize>}
impl PdfPageChoice {
    pub fn new(count:usize)->Self {Self {count,focus:0,chosen:(count>0).then_some(1).into_iter().collect()}}
    /// 🖱️ Toggles one page; a choice already at its limit takes no more.
    pub fn toggle(&mut self,page:usize) {
        if page==0 || page>self.count {return;}
        if !self.chosen.remove(&page) && self.chosen.len()<PDF_PAGES_CHOSEN {self.chosen.insert(page);}
    }
    pub fn press(&mut self,key:PdfChoiceKey)->Option<PdfChoiceOutcome> {
        let last=self.count.saturating_sub(1);
        match key {
            PdfChoiceKey::Previous=>self.focus=self.focus.saturating_sub(1),
            PdfChoiceKey::Next=>self.focus=(self.focus+1).min(last),
            PdfChoiceKey::First=>self.focus=0,
            PdfChoiceKey::Last=>self.focus=last,
            PdfChoiceKey::Toggle=>self.toggle(self.focus+1),
            PdfChoiceKey::All=>{
                let every=self.count.min(PDF_PAGES_CHOSEN);
                if self.chosen.len()==every {self.chosen.clear();} else {self.chosen=(1..=every).collect();}
            }
            PdfChoiceKey::Confirm=>return (!self.chosen.is_empty()).then(||PdfChoiceOutcome::Confirmed(self.chosen.iter().copied().collect())),
            PdfChoiceKey::Cancel=>return Some(PdfChoiceOutcome::Cancelled),
        }
        None
    }
}

fn plural(count:usize,one:(&str,&str),many:(&str,&str))->LocalizedLabel {
    let (en,de)=if count==1 {one} else {many};
    LocalizedLabel::native(&en.replace("{n}",&count.to_string()),&de.replace("{n}",&count.to_string()))
}
/// 🔢️ The list's count, read out with the list.
pub fn pages_summary(count:usize,chosen:usize)->LocalizedLabel {
    plural(count,(&format!("1 page, {chosen} selected"),&format!("1 Seite, {chosen} ausgewählt")),(&format!("{{n}} pages, {chosen} selected"),&format!("{{n}} Seiten, {chosen} ausgewählt")))
}
/// 🗣️ One row: its place, whether it is chosen, and its size in points.
pub fn page_row(page:usize,count:usize,chosen:bool,size:[f64;2])->LocalizedLabel {
    let (width,height)=(size[0].round(),size[1].round());
    let (en,de)=if chosen {("selected","ausgewählt")} else {("not selected","nicht ausgewählt")};
    LocalizedLabel::native(&format!("Page {page} of {count}, {en}, {width} × {height} pt"),&format!("Seite {page} von {count}, {de}, {width} × {height} pt"))
}
pub fn pages_confirm(chosen:usize)->LocalizedLabel {plural(chosen,("Import 1 page","1 Seite importieren"),("Import {n} pages","{n} Seiten importieren"))}
/// 🍂️ The further pages of one file of a drop that did not come in.
pub fn pages_left_out(name:&str,pages:usize)->LocalizedLabel {
    plural(pages,(&format!("1 page of {name} was left out."),&format!("1 Seite von {name} wurde ausgelassen.")),(&format!("{{n}} pages of {name} were left out."),&format!("{{n}} Seiten von {name} wurden ausgelassen.")))
}

#[cfg(test)]
#[path="🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
