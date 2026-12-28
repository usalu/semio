/** 📊️ Converts the first HTML table to tab-separated rows, preserving cell boundaries and spans. */
export function htmlClipboardTableTextV1(html:string,document:Document):string|undefined{
 const parsed=document.implementation.createHTMLDocument("");parsed.body.innerHTML=html;const table=parsed.querySelector("table");if(!table)return undefined;
 const rows:string[][]=[],occupied:number[][]=[];
 for(const [y,row] of Array.from(table.rows).entries()){
  const values=rows[y]??(rows[y]=[]),taken=occupied[y]??(occupied[y]=[]);let x=0;
  for(const cell of Array.from(row.cells)){while(taken[x])x++;const value=(cell.textContent??"").replace(/\r\n?/g,"\n"),width=cell.colSpan,height=cell.rowSpan||table.rows.length-y;
   values[x]=/[\t\n"]/.test(value)?'"'+value.replace(/"/g,'""')+'"':value;
   for(let dy=0;dy<height&&y+dy<table.rows.length;dy++){const target=occupied[y+dy]??(occupied[y+dy]=[]),line=rows[y+dy]??(rows[y+dy]=[]);for(let dx=0;dx<width;dx++){target[x+dx]=1;if(dy||dx)line[x+dx]="";}}x+=width;
  }
 }
 const width=Math.max(0,...rows.map(row=>row.length));return rows.map(row=>Array.from({length:width},(_,i)=>row[i]??"").join("\t")).join("\n");
}

/** 📋️ Reads the first HTML table from clipboard items when no plain text was supplied. */
export async function htmlClipboardItemTextV1(clipboard:Pick<Clipboard,"read">,document:Document):Promise<string|undefined>{
 try{for(const item of await clipboard.read()){if(!item.types.includes("text/html"))continue;const text=htmlClipboardTableTextV1(await(await item.getType("text/html")).text(),document);if(text!==undefined)return text;}}catch{return undefined;}return undefined;
}
