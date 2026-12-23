/** 🧫️ Authors the neutral CFF fixture: synthetic OTTO fonts built byte by byte, expectations taken from opentype.js. */
import {readFileSync,writeFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
const root=new URL("../../../../../../../../",import.meta.url);
const {default:opentype}=await import(new URL("node_modules/opentype.js/dist/opentype.module.js",root));
const u16=n=>[n>>8&255,n&255],u32=n=>[...u16(n>>>16),...u16(n&65535)];
const number=n=>{if(!Number.isInteger(n)){return[255,...u32(Math.round(n*65536)>>>0)];}if(n>=-107&&n<=107)return[n+139];if(n>=108&&n<=1131){const v=n-108;return[247+(v>>8),v&255];}if(n<=-108&&n>=-1131){const v=-n-108;return[251+(v>>8),v&255];}return[28,...u16(n&65535)];};
const operators={hstem:[1],vstem:[3],vmoveto:[4],rlineto:[5],hlineto:[6],vlineto:[7],rrcurveto:[8],callsubr:[10],return:[11],endchar:[14],hstemhm:[18],hintmask:[19],cntrmask:[20],rmoveto:[21],hmoveto:[22],vstemhm:[23],rcurveline:[24],rlinecurve:[25],vvcurveto:[26],hhcurveto:[27],callgsubr:[29],vhcurveto:[30],hvcurveto:[31],hflex:[12,34],flex:[12,35],hflex1:[12,36],flex1:[12,37]};
const charstring=text=>text.trim().split(/\s+/).filter(Boolean).flatMap(word=>word in operators?operators[word]:word.startsWith("x")?[parseInt(word.slice(1),16)]:number(Number(word)));
const index=items=>{if(!items.length)return[0,0];const offsets=[1];for(const item of items)offsets.push(offsets.at(-1)+item.length);return[...u16(items.length),2,...offsets.flatMap(u16),...items.flat()];};
const wide=n=>[29,...u32(n>>>0)];
const real=n=>{const nibbles=[...String(n)].map(c=>c==="."?10:c==="-"?14:Number(c));nibbles.push(15);if(nibbles.length%2)nibbles.push(15);const out=[30];for(let at=0;at<nibbles.length;at+=2)out.push(nibbles[at]*16+nibbles[at+1]);return out;};
const matrixEntry=m=>m?[...m.flatMap(real),12,7]:[];
function cff({glyphs,locals=[],globals=[],charset=null,charsetFormat=0,fonts=null,selectFormat=3,select=null,matrix=null}){
 const strings=[],charstrings=index(glyphs.map(charstring)),gsubr=index(globals.map(charstring));
 let charsetBytes=[];
 if(charset){if(charsetFormat===0)charsetBytes=[0,...charset.flatMap(u16)];else charsetBytes=[charsetFormat,...charset.flatMap(sid=>[...u16(sid),...(charsetFormat===1?[0]:[0,0])])];}
 let selectBytes=[];
 if(fonts){if(selectFormat===0)selectBytes=[0,...select];else{const ranges=[];select.forEach((fd,gid)=>{if(!gid||select[gid-1]!==fd)ranges.push([gid,fd]);});selectBytes=[3,...u16(ranges.length),...ranges.flatMap(([gid,fd])=>[...u16(gid),fd]),...u16(select.length)];}}
 const header=[1,0,4,4],names=index([[65]]),stringIndex=index(strings);
 const topLength=offsets=>[...(fonts?[...number(0),...number(0),...number(0),12,30]:[]),...(charset?[...wide(offsets.charset),15]:[]),...wide(offsets.charstrings),17,...matrixEntry(matrix),...(fonts?[...wide(offsets.array),12,36,...wide(offsets.select),12,37]:[...wide(offsets.privateLength),...wide(offsets.private),18])];
 const zero={charset:0,charstrings:0,array:0,select:0,private:0,privateLength:0};
 let at=header.length+names.length+index([topLength(zero)]).length+stringIndex.length+gsubr.length;
 const offsets={...zero};offsets.charset=at;at+=charsetBytes.length;offsets.select=at;at+=selectBytes.length;offsets.charstrings=at;at+=charstrings.length;
 const privates=(fonts??[{locals,matrix:null}]).map(font=>{const subrs=index((font.locals??[]).map(charstring));const dict=font.locals?.length?[...wide(6),19]:[];return{dict,subrs:font.locals?.length?subrs:[],matrix:font.matrix};});
 let array=[];
 if(fonts){offsets.array=at;const dicts=offs=>index(privates.map((p,i)=>[...matrixEntry(p.matrix),...wide(p.dict.length),...wide(offs[i]),18]));at+=dicts(privates.map(()=>0)).length;const offs=[];for(const p of privates){offs.push(at);at+=p.dict.length+p.subrs.length;}array=dicts(offs);}
 else{offsets.private=at;offsets.privateLength=privates[0].dict.length;}
 return[...header,...names,...index([topLength(offsets)]),...stringIndex,...gsubr,...charsetBytes,...selectBytes,...charstrings,...array,...privates.flatMap(p=>[...p.dict,...p.subrs])];
}
function sfnt(table,count,unitsPerEm=1000){
 const head=new Array(54).fill(0);head.splice(0,4,0,1,0,0);head.splice(12,4,95,15,60,245);head.splice(18,2,...u16(unitsPerEm));
 const hhea=new Array(36).fill(0);hhea.splice(0,4,0,1,0,0);hhea.splice(34,2,...u16(count));
 const hmtx=Array.from({length:count},()=>[...u16(500),0,0]).flat();
 const cmap=[0,0,0,1,0,3,0,1,0,0,0,12,0,4,0,24,0,0,0,2,0,2,0,0,0,0,255,255,0,0,255,255,0,1,0,0];
 const tables=[["CFF ",table],["cmap",cmap],["head",head],["hhea",hhea],["hmtx",hmtx],["maxp",[0,0,80,0,...u16(count)]],["name",[0,0,0,0,0,6]]];
 const out=[79,84,84,79,...u16(tables.length),0,64,0,2,0,48];let at=12+tables.length*16;const body=[];
 for(const[tag,data]of tables){out.push(...Buffer.from(tag,"latin1"),0,0,0,0,...u32(at),...u32(data.length));const padded=[...data,...new Array((4-data.length%4)%4).fill(0)];body.push(...padded);at+=padded.length;}
 return Buffer.from([...out,...body]);
}
const font=(spec,unitsPerEm)=>sfnt(cff(spec),spec.glyphs.length,unitsPerEm);
const round=v=>v===0?0:v;
const oracle=(bytes,glyph)=>opentype.parse(bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.length)).glyphs.get(glyph).path.commands.map(c=>c.type==="Z"?["Z"]:c.type==="C"?["C",c.x1,c.y1,c.x2,c.y2,c.x,c.y].map(v=>typeof v==="number"?round(v):v):[c.type,round(c.x),round(c.y)]);
const outlines=[];
const add=(name,spec,expected)=>{const bytes=font(spec);outlines.push({name,font:bytes.toString("hex"),oracle:!expected?"both":spec.matrix?"none":"ttfParser",glyphs:expected??spec.glyphs.map((_,glyph)=>oracle(bytes,glyph))});};
add("path operators",{glyphs:[
 "endchar",
 "250 10 20 rmoveto 30 0 0 40 rlineto 5 6 7 hlineto 8 9 vlineto 1 2 3 4 5 6 rrcurveto 6 5 4 3 2 1 1 1 rcurveline 2 2 1 2 3 4 5 6 rlinecurve endchar",
 "0 0 rmoveto 3 10 20 30 40 vvcurveto 10 20 30 40 vvcurveto 3 10 20 30 40 hhcurveto 10 20 30 40 1 2 3 4 hhcurveto endchar",
 "0 0 rmoveto 10 20 30 40 hvcurveto 10 20 30 40 5 6 7 8 hvcurveto 10 20 30 40 50 vhcurveto 1 2 3 4 5 6 7 8 9 vhcurveto endchar",
 "100 100 rmoveto 1 2 3 4 5 6 7 8 9 10 11 12 50 flex 10 20 30 40 50 60 70 hflex 1 2 3 4 5 6 7 8 9 hflex1 50 1 50 1 50 1 -10 1 -10 1 7 flex1 1 50 1 50 1 50 1 -10 1 -10 7 flex1 endchar",
 "40 1 2 3 4 hstemhm 5 6 7 8 vstemhm 1 2 3 4 5 6 hintmask xaa cntrmask x55 hintmask x00 10 10 rmoveto 20 hlineto endchar",
 "300 120 hmoveto 30 vlineto 108 -108 rlineto 1131 -1131 rlineto 1132 -1132 rlineto 0.5 -2.25 rlineto 40 vmoveto -7 hlineto endchar",
 "700 endchar",
]});
add("subroutines",{locals:["10 0 rlineto return","-107 callgsubr 0 10 rlineto return"],globals:["5 5 rlineto return","-106 callsubr return","endchar"],glyphs:["endchar","0 0 rmoveto -107 callsubr -106 callsubr -106 callgsubr -105 callgsubr","0 0 rmoveto -107 callsubr endchar"]});
for(const selectFormat of [0,3])add(`cid fdselect format ${selectFormat}`,{selectFormat,fonts:[{locals:["10 0 rlineto return"]},{locals:["0 20 rlineto return"]},{}],select:[0,0,1,1,2,0],glyphs:["endchar","0 0 rmoveto -107 callsubr endchar","0 0 rmoveto -107 callsubr endchar","1 1 rmoveto -107 callsubr -107 callsubr endchar","2 2 rmoveto 3 hlineto endchar","5 5 rmoveto -107 callsubr endchar"]});
const accentGlyphs=["endchar","50 0 rmoveto 100 0 rlineto 0 100 rlineto endchar","10 700 rmoveto 40 80 rlineto -20 0 rlineto endchar","600 120 30 65 194 endchar"];
const contour=(x,y,deltas)=>{const out=[["M",x,y]];for(const[dx,dy]of deltas){x+=dx;y+=dy;out.push(["L",x,y]);}out.push(["Z"]);return out;};
const baseContour=contour(50,0,[[100,0],[0,100]]),accentContour=contour(10,700,[[40,80],[-20,0]]);
for(const charsetFormat of [0,1,2])add(`accented endchar charset format ${charsetFormat}`,{charset:[34,125,171],charsetFormat,glyphs:accentGlyphs},[[],baseContour,accentContour,[...baseContour,...contour(130,730,[[40,80],[-20,0]])]]);
add("font matrix",{matrix:[0.002,0,0,0.002,0,0],glyphs:["endchar","10 20 rmoveto 30 40 rlineto endchar"]},[[],contour(20,40,[[60,80]])]);
add("cid font dict matrix",{matrix:[1,0,0,1,0,0],fonts:[{matrix:[0.001,0,0,0.001,0,0]},{matrix:[0.003,0,0,0.003,0,0]}],select:[0,1],glyphs:["endchar","10 20 rmoveto 30 40 rlineto endchar"]},[[],contour(30,60,[[90,120]])]);
const many=(word,count)=>Array.from({length:count},()=>word).join(" ");
const hostileRows=[
 ["subroutine recursion","-107 callsubr","CFF subroutine depth limit exceeded"],
 ["subroutine fan out","-106 callsubr endchar","CFF CharString operation limit exceeded"],
 ["operand stack overflow",many("1",49)+" endchar","CFF operand stack limit exceeded"],
 ["subroutine index past end","100 callsubr endchar","Invalid CFF subroutine index"],
 ["negative subroutine index","-200 callgsubr endchar","Invalid CFF subroutine index"],
 ["call without operand","callsubr endchar","Invalid CFF CharString operands"],
 ["return outside subroutine","return","Unsupported CFF CharString operator"],
 ["reserved operator","x02 endchar","Unsupported CFF CharString operator"],
 ["arithmetic operator","1 2 x0c x0a endchar","Unsupported CFF CharString operator"],
 ["line before moveto","1 2 rlineto endchar","CFF CharString path lacks moveto"],
 ["missing endchar","0 0 rmoveto","CFF CharString ends without endchar"],
 ["truncated number","x1c x01","Truncated CFF CharString"],
 ["hintmask past end","1 2 hintmask","Truncated CFF CharString"],
 ["too many hints",many(many("1",48)+" hstem",4)+" 1 2 hstem endchar","CFF hint limit exceeded"],
 ["odd line operands","0 0 rmoveto 1 2 3 rlineto endchar","Invalid CFF CharString operands"],
 ["short flex","0 0 rmoveto 1 2 3 flex endchar","Invalid CFF CharString operands"],
 ["move without operands","rmoveto endchar","Invalid CFF CharString operands"],
 ["accent without charset entry","1 2 3 4 endchar","Invalid CFF charset"],
];
const deep=Array.from({length:8},(_,at)=>many(`${at+2-107} callsubr`,20)+" return");
const hostileBytes=font({locals:["-107 callsubr",...deep,"return"],glyphs:hostileRows.map(row=>row[1])});
const hostile={font:hostileBytes.toString("hex"),glyphs:hostileRows.map(([name,,message])=>({name,message}))};
const base=font({glyphs:["endchar","0 0 rmoveto 1 2 rlineto endchar"]});
const cffAt=base.readUInt32BE(20);
const patch=(name,at,bytes,message)=>({name,at,bytes,message});
const patches={font:base.toString("hex"),rows:[
 patch("unknown sfnt flavor",0,[0x74,0x74,0x63,0x66],"Font requires TrueType or CFF SFNT outlines"),
 patch("missing CFF table",12,[...Buffer.from("CFF2")],"Required font table missing"),
 patch("CFF table past end",24,[0,1,0,0],"Font byte span exceeded"),
 patch("major version two",cffAt,[2],"Invalid CFF header"),
 patch("absolute offset size zero",cffAt+3,[0],"Invalid CFF header"),
 patch("INDEX offset size five",cffAt+6,[5],"Invalid CFF INDEX"),
 patch("INDEX first offset",cffAt+7,[0,9],"Invalid CFF INDEX"),
 {name:"glyph count",font:sfnt(cff({glyphs:["endchar","endchar"]}),3).toString("hex"),at:0,bytes:[],message:"CFF glyph count differs from font"},
]};
const directory="🧰️framework/🔨️modules/📚️compiler/🌍️world/🔤️fonts/";
const libertinus=["📖️LibertinusSerif-Regular.otf","🖋️LibertinusSerif-Italic.otf"].map(file=>{const bytes=readFileSync(new URL(encodeURI(directory+file),root));const parsed=opentype.parse(bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.length));const totals={file,glyphs:parsed.numGlyphs,unitsPerEm:parsed.unitsPerEm,move:0,line:0,cubic:0,close:0,coordinateSum:0};for(let glyph=0;glyph<parsed.numGlyphs;glyph++)for(const c of parsed.glyphs.get(glyph).path.commands){totals[{M:"move",L:"line",C:"cubic",Z:"close"}[c.type]]++;for(const key of ["x1","y1","x2","y2","x","y"])if(key in c)totals.coordinateSum+=c[key];}return totals;});
const fixture={libertinus,characters:" éÄñÅgß",kerningPairs:["AV","To","Ty","Wa","Yo","ff","T.","nn","ÄV"],maximumWork:200000,outlines,hostile,patches};
writeFileSync(new URL(encodeURI("🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🔡️cff/🧪️tests/🧫️fixtures/🔣️.json"),root),JSON.stringify(fixture)+"\n");
for(const row of outlines)console.log(row.name,JSON.stringify(row.glyphs));
console.log(libertinus);
