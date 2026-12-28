//! 📚️ The files of one drop as one addition: the chosen pages of a single file side by side, else the first page of each, under limits shared by all; twin of `🟦️.ts`.
use std::collections::VecDeque;
use semio_ui_locale::{Locale,LocalizedLabel,Terminology};
use semio_s_artifact_draw_drawing_model::DrawingImageAsset;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use super::pages::{chosen_pages,default_page_sentences,one_file_hint,page_grid,pages_left_out};
use super::insert::{plan_pdf_insert,PdfInsertLayer,PdfPlacement};
use super::program::{PdfPageProgram,PdfRefusal};
use super::report::{pdf_import_sentences,pdf_notice_label,PdfDropped,PdfImportReport};
use super::{PdfImportJob,PdfImportLimits};

pub const PDF_BATCH_FILES:usize=8;
/// 📏️ Bytes of all files of one drop together: twice the ceiling of one file, of which only one is held at a time.
pub const PDF_BATCH_BYTES:usize=33_554_432;
/// 🧱️ The page group and its clip path, which every accepted file adds to what its page holds.
const WRAPPER_LAYERS:usize=2;

/// 📏️ What one drop may cost altogether.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PdfBatchLimits {pub page:PdfImportLimits,pub bytes:usize}
impl Default for PdfBatchLimits {
    fn default()->Self {Self {page:PdfImportLimits::default(),bytes:PDF_BATCH_BYTES}}
}
/// 📍️ Where the pages of one drop go; `root` prefixes every id.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PdfBatchPlacement {pub document:String,pub root:String,pub parent:Option<String>,pub index:Option<usize>,pub centre:Option<[f64;2]>}
/// 📦️ Everything the drop publishes at once, and what to say about it.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PdfBatchResult {pub layers:Vec<PdfInsertLayer>,pub assets:Vec<(String,DrawingImageAsset)>,pub selected:Vec<String>,pub notice:Option<LocalizedLabel>}

/// ⏳️ The resumable import of a file list: the host reads the file [`PdfBatch::awaiting`] names, tells its page count, maps each page [`PdfBatch::page_awaiting`] names and the batch interprets it.
pub struct PdfBatch {
    names:Vec<Option<String>>,pages:Option<String>,placement:PdfBatchPlacement,limits:PdfBatchLimits,chunk:usize,
    current:usize,queue:VecDeque<usize>,chosen:usize,count:usize,job:Option<PdfImportJob>,held:Vec<(String,DrawingSnapshot)>,used:PdfImportLimits,bytes:usize,
    result:PdfBatchResult,dropped:PdfDropped,left_out:Vec<(usize,String)>,pages_out:Vec<(usize,usize,String)>,partial:Vec<(usize,usize)>,cancelled:bool,
}

/// 🚫️ Why one file was left out, in English and German.
fn reason(code:&str)->(&'static str,&'static str) {
    match code.trim_start_matches("drawing.import.pdf-") {
        "choose"=>("too large","zu groß"),
        "encrypted"=>("protected","geschützt"),
        "unreadable"=>("not a readable PDF","keine lesbare PDF-Datei"),
        "structure"=>("built in a way the import cannot read","so aufgebaut, dass der Import sie nicht lesen kann"),
        "page-out-of-range"=>("no such page","keine solche Seite"),
        "pages-too-many"=>("more than 64 pages","mehr als 64 Seiten"),
        "pages-empty"|"pages-syntax"|"pages-zero"|"pages-reversed"=>("pages not understood","Seitenangabe nicht verstanden"),
        "page-box"=>("no usable page size","keine verwendbare Seitengröße"),
        "too-many-operators"|"too-many-layers"|"too-many-segments"=>("too much content","zu viel Inhalt"),
        "list-limit"=>("over the limit for one drop","über der Grenze für einen Ablagevorgang"),
        "total-size"=>("over the size limit for one drop","über der Größengrenze für einen Ablagevorgang"),
        _=>("could not be imported","nicht importierbar"),
    }
}

impl PdfBatch {
    pub fn new(names:Vec<Option<String>>,pages:Option<String>,placement:PdfBatchPlacement,limits:PdfBatchLimits,chunk:usize)->Result<Self,&'static str> {
        if names.is_empty() || names.len()>PDF_BATCH_FILES {return Err("drawing.import.pdf-too-many-files");}
        let used=PdfImportLimits {operators:0,layers:0,segments:0,form_depth:0,image_pixels:0};
        let pages=pages.filter(|text|!text.trim().is_empty());
        Ok(Self {names,pages,placement,limits,chunk,current:0,queue:VecDeque::new(),chosen:0,count:0,job:None,held:Vec::new(),used,bytes:0,result:Default::default(),dropped:Default::default(),left_out:Vec::new(),pages_out:Vec::new(),partial:Vec::new(),cancelled:false})
    }
    pub fn files(&self)->usize {self.names.len()}
    /// 🔢️ The position of the file in work, from zero.
    pub fn current(&self)->usize {self.current}
    /// 🙋️ The file the host has to read next; none while its pages are in work or after the last.
    pub fn awaiting(&self)->Option<usize> {(!self.cancelled && self.job.is_none() && self.queue.is_empty() && self.current<self.names.len()).then_some(self.current)}
    /// 📄️ The 1-based page of the file read last that the host has to map next.
    pub fn page_awaiting(&self)->Option<usize> {self.queue.front().copied().filter(|_|!self.cancelled && self.job.is_none())}
    pub fn done(&self)->bool {!self.cancelled && self.current>=self.names.len()}
    /// ⚖️ Charges the awaited file's size before it is read; a file over a limit is left out.
    pub fn admit_bytes(&mut self,length:usize,file_maximum:usize)->bool {
        if self.awaiting().is_none() {return false;}
        if length>file_maximum {self.fail("drawing.import.pdf-choose");return false;}
        if length>self.limits.bytes.saturating_sub(self.bytes) {self.fail("drawing.import.pdf-total-size");return false;}
        self.bytes+=length;
        true
    }
    /// ☑️ Takes the page count of the awaited file and decides which of its pages come in.
    pub fn choose(&mut self,count:usize) {
        if self.awaiting().is_none() {return;}
        match chosen_pages(self.pages.as_deref(),count,self.names.len()) {
            Ok(pages)=>{self.chosen=pages.len();self.count=count;self.queue=pages.into();}
            Err(refusal)=>self.fail(refusal.code()),
        }
    }
    /// 🚫️ Leaves the file in work out for `code`.
    pub fn fail(&mut self,code:&str) {
        if self.cancelled || self.current>=self.names.len() {return;}
        self.job=None;
        self.queue.clear();
        self.held.clear();
        self.left_out.push((self.current,code.to_owned()));
        self.current+=1;
    }
    /// 🚫️ Leaves the page in work out for `code`; with a single chosen page that is its file.
    pub fn fail_page(&mut self,code:&str) {
        if self.chosen<2 {return self.fail(code);}
        let Some(&page)=self.queue.front() else {return;};
        self.job=None;
        self.pages_out.push((self.current,page,code.to_owned()));
        self.turn();
    }
    fn refuse(&mut self,refusal:PdfRefusal) {
        let shared=matches!(refusal,PdfRefusal::TooManyOperators|PdfRefusal::TooManyLayers|PdfRefusal::TooManySegments) && self.used.layers>0;
        self.fail_page(if shared {"drawing.import.pdf-list-limit"} else {refusal.code()});
    }
    /// 📥️ Takes the awaited page; without a chosen page count, the page the program names.
    pub fn supply(&mut self,program:PdfPageProgram) {
        if self.cancelled || self.job.is_some() || self.current>=self.names.len() {return;}
        if self.queue.is_empty() {
            self.chosen=1;
            self.count=program.pages;
            self.queue.push_back(program.page);
        }
        let total=self.limits.page;
        let left=PdfImportLimits {operators:total.operators.saturating_sub(self.used.operators),layers:total.layers.saturating_sub(self.used.layers+WRAPPER_LAYERS),segments:total.segments.saturating_sub(self.used.segments),form_depth:total.form_depth,image_pixels:total.image_pixels.saturating_sub(self.used.image_pixels)};
        let root=self.root();
        match PdfImportJob::rooted(program,&self.placement.document,&root,left) {
            Ok(job)=>self.job=Some(job),
            Err(refusal)=>self.refuse(refusal),
        }
    }
    fn root(&self)->String {
        match self.queue.front() {
            Some(page) if self.chosen>1=>format!("{}-{}-{page}",self.placement.root,self.current),
            _=>format!("{}-{}",self.placement.root,self.current),
        }
    }
    /// ⏭️ Interprets at most `maximum` operators of the page in work.
    pub fn advance(&mut self,maximum:usize)->Result<(),PdfRefusal> {
        if self.cancelled {return Err(PdfRefusal::Cancelled);}
        let Some(job)=self.job.as_mut() else {return Ok(());};
        match job.advance(maximum) {
            Err(refusal)=>self.refuse(refusal),
            Ok(progress) if progress.done=>self.accept(),
            Ok(_)=>{}
        }
        Ok(())
    }
    fn accept(&mut self) {
        let Some(mut job)=self.job.take() else {return;};
        let usage=job.usage();
        let (document,report)=match job.take() {Ok(taken)=>taken,Err(refusal)=>return self.refuse(refusal)};
        self.used.operators+=usage.operators;
        self.used.layers+=usage.layers+WRAPPER_LAYERS;
        self.used.segments+=usage.segments;
        self.used.image_pixels+=usage.image_pixels;
        for (kind,count) in report.dropped {*self.dropped.entry(kind).or_insert(0)+=count;}
        let root=self.root();
        self.held.push((root,document));
        self.turn();
    }
    fn turn(&mut self) {
        self.queue.pop_front();
        if self.queue.is_empty() {self.close_file();}
    }
    /// 📌️ Places the accepted pages of the file in work: several chosen ones side by side, else cascaded by file.
    fn close_file(&mut self) {
        let held=std::mem::take(&mut self.held);
        if !held.is_empty() {
            let sizes=held.iter().map(|(_,page)|page.artboard.as_ref().map_or([0.0,0.0],|board|[board.width,board.height])).collect::<Vec<_>>();
            let corners=(self.chosen>1).then(||page_grid(&sizes,self.placement.centre));
            for (at,(root,document)) in held.into_iter().enumerate() {
                let accepted=self.result.selected.len();
                let (centre,step)=match &corners {
                    Some(corners)=>(Some([corners[at][0]+sizes[at][0]/2.0,corners[at][1]+sizes[at][1]/2.0]),0),
                    None=>(self.placement.centre,accepted),
                };
                let placement=PdfPlacement {parent:self.placement.parent.clone(),index:self.placement.index.map(|index|index+accepted),centre,step};
                let insert=plan_pdf_insert(document,&root,&placement,self.chunk);
                self.result.layers.extend(insert.layers);
                self.result.assets.extend(insert.assets);
                self.result.selected.push(insert.selected);
            }
            if self.count>1 && (self.names.len()>1 || self.pages.is_none()) {self.partial.push((self.current,self.count));}
        }
        self.chosen=0;
        self.current+=1;
    }
    /// ✋️ Releases everything; nothing of the drop is published.
    pub fn cancel(&mut self) {
        self.cancelled=true;
        self.job=None;
        self.queue.clear();
        self.held.clear();
        self.result=Default::default();
    }
    fn name(&self,at:usize)->(String,String) {
        match &self.names[at] {
            Some(name)=>(name.clone(),name.clone()),
            None=>(format!("file {}",at+1),format!("Datei {}",at+1)),
        }
    }
    /// 📣️ The files and pages left out and why, then what the accepted ones lack.
    fn notice(&self)->Option<LocalizedLabel> {
        let mut sentences=Vec::new();
        let (files,none,out)=(self.names.len(),self.result.selected.is_empty(),self.left_out.len());
        if out>0 {
            let (en,de):(Vec<_>,Vec<_>)=self.left_out.iter().map(|(at,code)|{
                let ((en,de),(name_en,name_de))=(reason(code),self.name(*at));
                (format!("{name_en} ({en})"),format!("{name_de} ({de})"))
            }).unzip();
            let (head_en,head_de)=match (none,files,out) {
                (true,1,_)=>("The file was not imported".to_owned(),"Die Datei wurde nicht importiert".to_owned()),
                (true,_,_)=>(format!("None of the {files} files was imported"),format!("Keine der {files} Dateien wurde importiert")),
                (_,_,1)=>("1 file was left out".to_owned(),"1 Datei wurde ausgelassen".to_owned()),
                _=>(format!("{out} files were left out"),format!("{out} Dateien wurden ausgelassen")),
            };
            sentences.push((format!("{head_en}: {}.",en.join("; ")),format!("{head_de}: {}.",de.join("; "))));
        }
        for (at,page,code) in &self.pages_out {
            let ((en,de),(name_en,name_de))=(reason(code),self.name(*at));
            sentences.push((format!("Page {page} of {name_en} was left out ({en})."),format!("Seite {page} von {name_de} wurde ausgelassen ({de}).")));
        }
        if !none {
            if files==1 {
                sentences.extend(self.partial.iter().flat_map(|(_,count)|default_page_sentences(*count)));
            } else if !self.partial.is_empty() {
                for (at,count) in &self.partial {
                    let (name_en,name_de)=self.name(*at);
                    let english=pages_left_out(&name_en,count-1).resolve(Terminology::Native,Locale::En).to_owned();
                    let german=pages_left_out(&name_de,count-1).resolve(Terminology::Native,Locale::De).to_owned();
                    sentences.push((english,german));
                }
                sentences.push(one_file_hint());
            }
            sentences.extend(pdf_import_sentences(&PdfImportReport {pages:1,page:1,dropped:self.dropped.clone()}));
        }
        pdf_notice_label(sentences)
    }
    /// 📤️ The one publication of the drop, once every file is done; no layers when none could be imported.
    pub fn take(&mut self)->Result<PdfBatchResult,PdfRefusal> {
        if !self.done() {return Err(if self.cancelled {PdfRefusal::Cancelled} else {PdfRefusal::Unavailable});}
        let notice=self.notice();
        let mut result=std::mem::take(&mut self.result);
        result.notice=notice;
        Ok(result)
    }
}
