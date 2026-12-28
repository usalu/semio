/** 📑️ Choosing and placing the pages of a PDF: the typed page range, the grid, the list's keyboard rules and its texts; twin of `🦀️.rs`. */
import type {PdfLabel} from "../📢️report/🟦️.ts";

/** 🔢️ Most pages one import takes. */
export const PDF_PAGES_CHOSEN=64;
export const PDF_PAGE_GAP=24;
const COLUMNS=8,ONE_ROW=4,PAGE_LIMIT=1_000_000;

/** 🚫️ Why typed pages are refused. */
export const PDF_PAGES_REFUSALS={
  "drawing.import.pdf-pages-empty":{en:"Type page numbers, for example 1-3, 5, or all.",de:"Gib Seitenzahlen ein, zum Beispiel 1-3, 5, oder all."},
  "drawing.import.pdf-pages-syntax":{en:"Write pages like 1-3, 5, or all.",de:"Schreibe Seiten wie 1-3, 5, oder all."},
  "drawing.import.pdf-pages-zero":{en:"Page numbers start at 1.",de:"Seitenzahlen beginnen bei 1."},
  "drawing.import.pdf-page-out-of-range":{en:"The PDF has no page with that number.",de:"Die PDF-Datei hat keine Seite mit dieser Nummer."},
  "drawing.import.pdf-pages-reversed":{en:"A range starts with its smaller number.",de:"Ein Bereich beginnt mit der kleineren Zahl."},
  "drawing.import.pdf-pages-too-many":{en:"At most 64 pages can be imported at once.",de:"Höchstens 64 Seiten lassen sich auf einmal importieren."},
} as const;
export type PdfPagesRefusal=keyof typeof PDF_PAGES_REFUSALS;
export type PdfPagesParse={pages:number[]}|{refusal:PdfPagesRefusal};

/** 🔎️ Reads `1-3, 5` or `all` against a document of `count` pages: ascending, each once. */
export function parsePages(text:string,count:number):PdfPagesParse {
  const trimmed=text.trim(),refuse=(kind:string)=>({refusal:`drawing.import.pdf-${kind}` as PdfPagesRefusal});
  if(trimmed.toLowerCase()==="all"||trimmed==="*"){
    if(count>PDF_PAGES_CHOSEN)return refuse("pages-too-many");
    return count===0?refuse("page-out-of-range"):{pages:Array.from({length:count},(_,index)=>index+1)};
  }
  const pages=new Set<number>();
  for(const part of trimmed.split(/[,;]/).map(part=>part.trim()).filter(Boolean)){
    const range=/^([^-–]*)[-–](.*)$/s.exec(part),words=range?[range[1]!,range[2]!]:[part,part];
    const values:number[]=[];
    for(const word of words.map(word=>word.trim())){
      if(!/^[0-9]+$/.test(word))return refuse("pages-syntax");
      const value=Number(word);
      if(value===0)return refuse("pages-zero");
      if(value>count)return refuse("page-out-of-range");
      values.push(value);
    }
    const [first,last]=values as [number,number];
    if(last<first)return refuse("pages-reversed");
    if(last-first>=PDF_PAGES_CHOSEN)return refuse("pages-too-many");
    for(let page=first;page<=last;page++)pages.add(page);
    if(pages.size>PDF_PAGES_CHOSEN)return refuse("pages-too-many");
  }
  return pages.size?{pages:[...pages].sort((a,b)=>a-b)}:refuse("pages-empty");
}
/** ☑️ The pages one file of a gesture gives: the typed ones when it is the only file, else its first. */
export function chosenPages(pages:string|undefined,count:number,files:number):PdfPagesParse {
  if(files===1&&pages?.trim())return parsePages(pages,count);
  return count===0?{refusal:"drawing.import.pdf-page-out-of-range"}:{pages:[1]};
}
/** 🧐️ Refuses a typed range before a file is read, as far as it can be told without the page count. */
export function checkPages(text:string):PdfPagesRefusal|undefined {
  const trimmed=text.trim();
  if(!trimmed||trimmed.toLowerCase()==="all"||trimmed==="*")return undefined;
  const parsed=parsePages(trimmed,PAGE_LIMIT);
  return "refusal" in parsed?parsed.refusal:undefined;
}
/** 🍂️ What to say when a file of `count` pages gave only its first because none were named. */
export function defaultPageSentences(count:number):PdfLabel[] {
  if(count<2)return [];
  const example=count===2?"1-2":"1-3";
  return [
    {en:`Imported page 1 of ${count}.`,de:`Seite 1 von ${count} importiert.`},
    count===2?{en:"Page 2 was left out.",de:"Seite 2 wurde ausgelassen."}:{en:`Pages 2-${count} were left out.`,de:`Die Seiten 2-${count} wurden ausgelassen.`},
    {en:`To choose pages, run Import PDF with Pages, for example ${example} or all.`,de:`Zum Auswählen „PDF importieren“ mit Seiten ausführen, zum Beispiel ${example} oder all.`},
  ];
}
/** 🧭️ How to choose pages when several files came in together. */
export const ONE_FILE_HINT:PdfLabel={en:"To choose pages, run Import PDF with Pages for one file, for example 1-3 or all.",de:"Zum Auswählen „PDF importieren“ mit Seiten für eine einzelne Datei ausführen, zum Beispiel 1-3 oder all."};

/** ✍️ Ascending pages as the shortest typed text. */
export function formatPages(pages:readonly number[]):string {
  const parts:string[]=[];
  for(let at=0;at<pages.length;){
    let end=at;
    while(end+1<pages.length&&pages[end+1]===pages[end]!+1)end++;
    parts.push(end===at?String(pages[at]):`${pages[at]}-${pages[end]}`);
    at=end+1;
  }
  return parts.join(", ");
}
/** 🧮️ Top left corners of pages placed side by side in order: one row up to four, else a near square of at most eight columns; the block centred on `centre`, else at the origin. */
export function pageGrid(sizes:readonly [number,number][],centre?:[number,number]):[number,number][] {
  const count=sizes.length,columns=Math.max(1,count<=ONE_ROW?count:Math.min(COLUMNS,Math.ceil(Math.sqrt(count))));
  const corners:[number,number][]=[];
  let width=0,y=0;
  for(let at=0;at<count;at+=columns){
    const row=sizes.slice(at,at+columns);
    let x=0;
    for(const size of row){corners.push([x,y]);x+=size[0]+PDF_PAGE_GAP;}
    width=Math.max(width,x-PDF_PAGE_GAP);
    y+=Math.max(0,...row.map(size=>size[1]))+PDF_PAGE_GAP;
  }
  if(!centre)return corners;
  const dx=centre[0]-width/2,dy=centre[1]-(y-PDF_PAGE_GAP)/2;
  return corners.map(([x,top])=>[x+dx,top+dy]);
}
/** ⌨️ What a key does in the page list. */
export type PdfChoiceKey="previous"|"next"|"first"|"last"|"toggle"|"all"|"confirm"|"cancel";
/** 🏁️ How the list is left. */
export type PdfChoiceOutcome={confirmed:number[]}|{cancelled:true};
const PLAIN:Record<string,PdfChoiceKey>={ArrowUp:"previous",ArrowDown:"next",Home:"first",End:"last"," ":"toggle",Enter:"confirm",Escape:"cancel"};
/** ⌨️ The browser's key name and whether Ctrl or Cmd is held. */
export const choiceKey=(name:string,command:boolean):PdfChoiceKey|undefined=>command?name==="a"||name==="A"?"all":undefined:PLAIN[name];
/** ☑️ The page list: a focused row and the chosen pages; the first page is chosen at the start. */
export class PdfPageChoice {
  focus=0;readonly chosen=new Set<number>();
  constructor(readonly count:number){if(count>0)this.chosen.add(1);}
  pages():number[] {return [...this.chosen].sort((a,b)=>a-b);}
  /** 🖱️ Toggles one page; a choice already at its limit takes no more. */
  toggle(page:number):void {
    if(page<1||page>this.count)return;
    if(!this.chosen.delete(page)&&this.chosen.size<PDF_PAGES_CHOSEN)this.chosen.add(page);
  }
  press(key:PdfChoiceKey):PdfChoiceOutcome|undefined {
    const last=Math.max(0,this.count-1);
    if(key==="previous")this.focus=Math.max(0,this.focus-1);
    else if(key==="next")this.focus=Math.min(last,this.focus+1);
    else if(key==="first")this.focus=0;
    else if(key==="last")this.focus=last;
    else if(key==="toggle")this.toggle(this.focus+1);
    else if(key==="all"){
      const every=Math.min(this.count,PDF_PAGES_CHOSEN),full=this.chosen.size===every;
      this.chosen.clear();
      if(!full)for(let page=1;page<=every;page++)this.chosen.add(page);
    }
    else if(key==="confirm")return this.chosen.size?{confirmed:this.pages()}:undefined;
    else return {cancelled:true};
  }
}
const plural=(count:number,one:PdfLabel,many:PdfLabel):PdfLabel=>{const form=count===1?one:many;return {en:form.en.replace("{n}",String(count)),de:form.de.replace("{n}",String(count))};};
/** 🔢️ The list's count, read out with the list. */
export const pagesSummary=(count:number,chosen:number):PdfLabel=>plural(count,{en:`1 page, ${chosen} selected`,de:`1 Seite, ${chosen} ausgewählt`},{en:`{n} pages, ${chosen} selected`,de:`{n} Seiten, ${chosen} ausgewählt`});
/** 🗣️ One row: its place, whether it is chosen, and its size in points. */
export function pageRow(page:number,count:number,chosen:boolean,size:[number,number]):PdfLabel {
  const measure=`${Math.round(size[0])} × ${Math.round(size[1])} pt`;
  return {en:`Page ${page} of ${count}, ${chosen?"selected":"not selected"}, ${measure}`,de:`Seite ${page} von ${count}, ${chosen?"ausgewählt":"nicht ausgewählt"}, ${measure}`};
}
export const pagesConfirm=(chosen:number):PdfLabel=>plural(chosen,{en:"Import 1 page",de:"1 Seite importieren"},{en:"Import {n} pages",de:"{n} Seiten importieren"});
/** 🍂️ The further pages of one file of a drop that did not come in. */
export const pagesLeftOut=(name:string,pages:number):PdfLabel=>plural(pages,{en:`1 page of ${name} was left out.`,de:`1 Seite von ${name} wurde ausgelassen.`},{en:`{n} pages of ${name} were left out.`,de:`{n} Seiten von ${name} wurden ausgelassen.`});
