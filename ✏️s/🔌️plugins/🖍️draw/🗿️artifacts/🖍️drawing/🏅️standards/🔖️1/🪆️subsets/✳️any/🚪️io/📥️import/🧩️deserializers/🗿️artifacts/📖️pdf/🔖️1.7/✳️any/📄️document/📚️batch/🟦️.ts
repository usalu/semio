/** 📚️ The files of one drop as one addition: the chosen pages of a single file side by side, else the first page of each, under limits shared by all; twin of `🦀️.rs`. */
import {binary64Value} from "@semio-tech/framework/value/ieee754";
import {chosenPages,defaultPageSentences,ONE_FILE_HINT,pageGrid,pagesLeftOut} from "../📑️pages/🟦️.ts";
import type {DrawingImageAsset} from "../../../../../../../../../🧬️schema/🟦️.ts";
import {PdfImportJob,PDF_IMPORT_LIMITS,type PdfImportLimits} from "../🟦️.ts";
import {planPdfInsert,type PdfInsertLayer} from "../📥️insert/🟦️.ts";
import {PdfRefusal,type PdfPageProgram} from "../📜️program/🟦️.ts";
import {pdfImportSentences,pdfNoticeLabel,type PdfDropped,type PdfDroppedKind,type PdfLabel} from "../📢️report/🟦️.ts";

export const PDF_BATCH_FILES=8;
/** 📏️ Bytes of all files of one drop together: twice the ceiling of one file, of which only one is held at a time. */
export const PDF_BATCH_BYTES=33_554_432;
/** 🧱️ The page group and its clip path, which every accepted file adds to what its page holds. */
const WRAPPER_LAYERS=2;

/** 📏️ What one drop may cost altogether. */
export interface PdfBatchLimits {page:PdfImportLimits;bytes:number}
export const PDF_BATCH_LIMITS:PdfBatchLimits={page:PDF_IMPORT_LIMITS,bytes:PDF_BATCH_BYTES};
/** 📍️ Where the pages of one drop go; `root` prefixes every id. */
export interface PdfBatchPlacement {document:string;root:string;parent?:string;index?:number;centre?:[number,number]}
/** 📦️ Everything the drop publishes at once, and what to say about it. */
export interface PdfBatchResult {layers:PdfInsertLayer[];assets:[string,DrawingImageAsset][];selected:string[];notice:PdfLabel|undefined}

/** 🚫️ Why one file was left out. */
const REASONS:Record<string,PdfLabel>={
  choose:{en:"too large",de:"zu groß"},encrypted:{en:"protected",de:"geschützt"},unreadable:{en:"not a readable PDF",de:"keine lesbare PDF-Datei"},
  structure:{en:"built in a way the import cannot read",de:"so aufgebaut, dass der Import sie nicht lesen kann"},
  "page-out-of-range":{en:"no such page",de:"keine solche Seite"},"pages-too-many":{en:"more than 64 pages",de:"mehr als 64 Seiten"},
  "pages-empty":{en:"pages not understood",de:"Seitenangabe nicht verstanden"},"pages-syntax":{en:"pages not understood",de:"Seitenangabe nicht verstanden"},"pages-zero":{en:"pages not understood",de:"Seitenangabe nicht verstanden"},"pages-reversed":{en:"pages not understood",de:"Seitenangabe nicht verstanden"},"page-box":{en:"no usable page size",de:"keine verwendbare Seitengröße"},
  "too-many-operators":{en:"too much content",de:"zu viel Inhalt"},"too-many-layers":{en:"too much content",de:"zu viel Inhalt"},"too-many-segments":{en:"too much content",de:"zu viel Inhalt"},
  "list-limit":{en:"over the limit for one drop",de:"über der Grenze für einen Ablagevorgang"},"total-size":{en:"over the size limit for one drop",de:"über der Größengrenze für einen Ablagevorgang"},
};
const nothing=():PdfBatchResult=>({layers:[],assets:[],selected:[],notice:undefined});

const reasonOf=(code:string):PdfLabel=>REASONS[code.replace("drawing.import.pdf-","")]??{en:"could not be imported",de:"nicht importierbar"};

/** ⏳️ The resumable import of a file list: the host reads the file `awaiting` names, tells its page count, maps each page `pageAwaiting` names and the batch interprets it. */
export class PdfBatch {
  private position=0;private queue:number[]=[];private chosen=0;private count=0;private job:PdfImportJob|undefined;private held:[string,any][]=[];
  private used={operators:0,layers:0,segments:0,imagePixels:0};private bytes=0;
  private result=nothing();private dropped:PdfDropped={};private leftOut:[number,string][]=[];private pagesOut:[number,number,string][]=[];private partial:[number,number][]=[];
  private cancelled=false;private readonly pages:string|undefined;
  constructor(private readonly names:(string|undefined)[],pages:string|undefined,private readonly placement:PdfBatchPlacement,private readonly limits:PdfBatchLimits=PDF_BATCH_LIMITS,private readonly chunk=131_072){
    if(!names.length||names.length>PDF_BATCH_FILES)throw new RangeError("drawing.import.pdf-too-many-files");
    this.pages=pages?.trim()?pages:undefined;
  }
  files():number {return this.names.length;}
  /** 🔢️ The position of the file in work, from zero. */
  current():number {return this.position;}
  /** 🙋️ The file the host has to read next; none while its pages are in work or after the last. */
  awaiting():number|undefined {return !this.cancelled&&!this.job&&!this.queue.length&&this.position<this.names.length?this.position:undefined;}
  /** 📄️ The 1-based page of the file read last that the host has to map next. */
  pageAwaiting():number|undefined {return !this.cancelled&&!this.job?this.queue[0]:undefined;}
  done():boolean {return !this.cancelled&&this.position>=this.names.length;}
  /** ⚖️ Charges the awaited file's size before it is read; a file over a limit is left out. */
  admitBytes(length:number,fileMaximum:number):boolean {
    if(this.awaiting()===undefined)return false;
    if(length>fileMaximum){this.fail("drawing.import.pdf-choose");return false;}
    if(length>this.limits.bytes-this.bytes){this.fail("drawing.import.pdf-total-size");return false;}
    this.bytes+=length;
    return true;
  }
  /** ☑️ Takes the page count of the awaited file and decides which of its pages come in. */
  choose(count:number):void {
    if(this.awaiting()===undefined)return;
    const chosen=chosenPages(this.pages,count,this.names.length);
    if("refusal" in chosen){this.fail(chosen.refusal);return;}
    this.chosen=chosen.pages.length;this.count=count;this.queue=chosen.pages;
  }
  /** 🚫️ Leaves the file in work out for `code`. */
  fail(code:string):void {
    if(this.cancelled||this.position>=this.names.length)return;
    this.job=undefined;this.queue=[];this.held=[];
    this.leftOut.push([this.position,code]);
    this.position++;
  }
  /** 🚫️ Leaves the page in work out for `code`; with a single chosen page that is its file. */
  failPage(code:string):void {
    if(this.chosen<2){this.fail(code);return;}
    const page=this.queue[0];
    if(page===undefined)return;
    this.job=undefined;
    this.pagesOut.push([this.position,page,code]);
    this.turn();
  }
  private refuse(error:unknown):void {
    if(!(error instanceof PdfRefusal))throw error;
    const shared=["too-many-operators","too-many-layers","too-many-segments"].includes(error.kind)&&this.used.layers>0;
    this.failPage(shared?"drawing.import.pdf-list-limit":error.code);
  }
  /** 📥️ Takes the awaited page; without a chosen page count, the page the program names. */
  supply(program:PdfPageProgram):void {
    if(this.cancelled||this.job||this.position>=this.names.length)return;
    if(!this.queue.length){this.chosen=1;this.count=program.pages??1;this.queue=[program.page??1];}
    const total=this.limits.page,used=this.used;
    const left:PdfImportLimits={operators:Math.max(0,total.operators-used.operators),layers:Math.max(0,total.layers-used.layers-WRAPPER_LAYERS),segments:Math.max(0,total.segments-used.segments),formDepth:total.formDepth,imagePixels:Math.max(0,total.imagePixels-used.imagePixels)};
    try{this.job=new PdfImportJob(program,this.placement.document,left,this.root());}catch(error){this.refuse(error);}
  }
  private root():string {return this.chosen>1?`${this.placement.root}-${this.position}-${this.queue[0]}`:`${this.placement.root}-${this.position}`;}
  /** ⏭️ Interprets at most `maximum` operators of the page in work. */
  advance(maximum:number):void {
    if(this.cancelled)throw new PdfRefusal("cancelled");
    if(!this.job)return;
    try{if(this.job.advance(maximum).done)this.accept();}catch(error){this.refuse(error);}
  }
  private accept():void {
    const job=this.job!,usage=job.usage(),{document,report}=job.take();
    this.job=undefined;
    this.used.operators+=usage.operators;this.used.layers+=usage.layers+WRAPPER_LAYERS;this.used.segments+=usage.segments;this.used.imagePixels+=usage.imagePixels;
    for(const [kind,count] of Object.entries(report.dropped) as [PdfDroppedKind,number][])this.dropped[kind]=(this.dropped[kind]??0)+count;
    this.held.push([this.root(),document]);
    this.turn();
  }
  private turn():void {
    this.queue.shift();
    if(!this.queue.length)this.closeFile();
  }
  /** 📌️ Places the accepted pages of the file in work: several chosen ones side by side, else cascaded by file. */
  private closeFile():void {
    const held=this.held,{parent,index,centre}=this.placement;
    this.held=[];
    if(held.length){
      const sizes=held.map(([,page]):[number,number]=>page.artboard?[binary64Value(page.artboard.width),binary64Value(page.artboard.height)]:[0,0]);
      const corners=this.chosen>1?pageGrid(sizes,centre):undefined;
      held.forEach(([root,document],at)=>{
        const accepted=this.result.selected.length;
        const middle:[number,number]|undefined=corners?[corners[at]![0]+sizes[at]![0]/2,corners[at]![1]+sizes[at]![1]/2]:centre;
        const insert=planPdfInsert(document,root,{...(parent===undefined?{}:{parent}),...(index===undefined?{}:{index:index+accepted}),...(middle?{centre:middle}:{}),step:corners?0:accepted},this.chunk);
        this.result.layers.push(...insert.layers);this.result.assets.push(...insert.assets);this.result.selected.push(insert.selected);
      });
      if(this.count>1&&(this.names.length>1||this.pages===undefined))this.partial.push([this.position,this.count]);
    }
    this.chosen=0;
    this.position++;
  }
  /** ✋️ Releases everything; nothing of the drop is published. */
  cancel():void {this.cancelled=true;this.job=undefined;this.queue=[];this.held=[];this.result=nothing();}
  /** 📣️ The files and pages left out and why, then what the accepted ones lack. */
  private notice():PdfLabel|undefined {
    const sentences:PdfLabel[]=[],files=this.names.length,none=!this.result.selected.length,out=this.leftOut.length;
    const name=(at:number,word:string)=>this.names[at]??`${word} ${at+1}`;
    if(out){
      const entries=(locale:keyof PdfLabel,word:string)=>this.leftOut.map(([at,code])=>`${name(at,word)} (${reasonOf(code)[locale]})`).join("; ");
      const head:PdfLabel=none
        ?files===1?{en:"The file was not imported",de:"Die Datei wurde nicht importiert"}:{en:`None of the ${files} files was imported`,de:`Keine der ${files} Dateien wurde importiert`}
        :out===1?{en:"1 file was left out",de:"1 Datei wurde ausgelassen"}:{en:`${out} files were left out`,de:`${out} Dateien wurden ausgelassen`};
      sentences.push({en:`${head.en}: ${entries("en","file")}.`,de:`${head.de}: ${entries("de","Datei")}.`});
    }
    for(const [at,page,code] of this.pagesOut)sentences.push({en:`Page ${page} of ${name(at,"file")} was left out (${reasonOf(code).en}).`,de:`Seite ${page} von ${name(at,"Datei")} wurde ausgelassen (${reasonOf(code).de}).`});
    if(!none){
      if(files===1)sentences.push(...this.partial.flatMap(([,count])=>defaultPageSentences(count)));
      else if(this.partial.length){
        for(const [at,count] of this.partial)sentences.push({en:pagesLeftOut(name(at,"file"),count-1).en,de:pagesLeftOut(name(at,"Datei"),count-1).de});
        sentences.push(ONE_FILE_HINT);
      }
      sentences.push(...pdfImportSentences({pages:1,page:1,dropped:this.dropped}));
    }
    return pdfNoticeLabel(sentences);
  }
  /** 📤️ The one publication of the drop, once every file is done; no layers when none could be imported. */
  take():PdfBatchResult {
    if(!this.done())throw new PdfRefusal(this.cancelled?"cancelled":"unavailable");
    const result={...this.result,notice:this.notice()};
    this.result=nothing();
    return result;
  }
}
