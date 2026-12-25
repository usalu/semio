/** 🗓️ One closed month of a publication on the surfaces: linear bands on the scale all closed months share. */
import{RESULT_BANDS,RESULT_FIELDS,type IndexedResultBytes,type ResultField,type ResultLocale}from"../🟦️.ts";
const SLOTS=13,SLOT_BYTES=16,BOUNDS_BYTES=64;
const names={en:["January","February","March","April","May","June","July","August","September","October","November","December"],de:["Januar","Februar","März","April","Mai","Juni","Juli","August","September","Oktober","November","Dezember"]}as const;
const fields={en:["Conduction loss","Conduction gain","Solar transmitted","Solar absorbed"],de:["Wärmeleitungsverlust","Wärmeleitungsgewinn","Solare Transmission","Solare Absorption"]}as const;
function view(source:IndexedResultBytes,offset:number,count:number):DataView{const bytes=source.read(offset,count);if(!bytes)throw Error("invalid-energy-month-read");return new DataView(bytes.buffer,bytes.byteOffset,count);}
export class PublishedMonths{
 readonly periods:readonly(readonly[number,number])[];readonly bounds:readonly(readonly[number,number])[];
 private readonly source:IndexedResultBytes;private readonly rows:number;private readonly records:number;
 constructor(source:IndexedResultBytes){
  this.source=source;
  const counts=view(source,4,8),rows=counts.getUint32(0,true)+counts.getUint32(4,true),start=76+rows*24,header=view(source,start,64);
  const hours=header.getUint32(8,true),filled=header.getUint32(12,true),block=header.getUint32(56,true);
  if(!source.complete||header.getUint32(0,true)!==0x31535245||header.getUint32(52,true)!==rows||start+block+BOUNDS_BYTES+rows*SLOTS*SLOT_BYTES!==source.totalBytes)throw Error("invalid-energy-month-header");
  this.rows=rows;this.records=start+block+BOUNDS_BYTES;
  const scales=view(source,start+block,BOUNDS_BYTES);this.bounds=RESULT_FIELDS.map((_,field)=>[scales.getFloat64(field*16,true),scales.getFloat64(field*16+8,true)]as const);
  const first=Date.UTC(header.getUint32(16,true),header.getUint32(20,true)-1,header.getUint32(24,true)),periods:(readonly[number,number])[]=[];
  for(let hour=0;hour<hours&&periods.length<SLOTS;){const date=new Date(first+hour*3600000),year=date.getUTCFullYear(),month=date.getUTCMonth()+1,end=Math.min(hours,hour+(Date.UTC(year,month,1)-date.getTime())/3600000);if(end>filled)break;periods.push([year,month]);hour=end;}
  this.periods=periods;
 }
 kwh(row:number,month:number,field:number):number|undefined{if(row>=this.rows||month>=this.periods.length)return undefined;const at=(slot:number)=>view(this.source,this.records+(row*SLOTS+slot)*SLOT_BYTES+field*4,4).getFloat32(0,true);return at(month)-(month===0?0:at(month-1));}
 label(period:number,locale:ResultLocale):string{const found=this.periods[Math.min(period,this.periods.length)-1];if(!found)return locale==="en"?"Whole run":"Gesamter Lauf";const[year,month]=found,name=names[locale][month-1]!;return this.periods.filter(other=>other[1]===month).length>1?`${name} ${year}`:name;}
 color(row:number,period:number,field:ResultField):string|undefined{const column=RESULT_FIELDS.indexOf(field),value=this.kwh(row,Math.min(period,this.periods.length)-1,column);if(period<1||value===undefined)return undefined;const[low,high]=this.bounds[column]!;return RESULT_BANDS[high<=low?0:Math.min(7,Math.floor((value-low)/(high-low)*8))];}
 caption(period:number,field:ResultField,locale:ResultLocale):string{const column=RESULT_FIELDS.indexOf(field),number=(value:number)=>locale==="de"?value.toFixed(1).replace(".",","):value.toFixed(1),[low,high]=this.bounds[column]!;return`${fields[locale][column]} · ${this.label(period,locale)} · ${number(low)} – ${number(high)} kWh`;}
}
