/** 🧱 A witness of the closure graph (`{paths, tuples, typed, code, live, base}`) whose string columns are ids into a string table instead of arrays of strings: `paths`, `tuples` and `live` become `Uint32Array`s, `typed` three parallel columns (kind, path, fact), `code` a column of pairs. Readers use the column interface (`length`, `at(index)`, iteration, `toJSON()`), which an array also has, so a verdict that reads `witness.paths.at(index)` runs on both forms. `toJSON()` gives the plain witness back, so the stored chunks and their digests do not change. The columns are classes (methods on the prototype): an object with closures costs about 4 KB, a column about 100 bytes, and a graph has 25 000 witnesses of five columns each.
 * @see ./🧪️tests/bounded.test.ts */
const factText=fact=>fact===undefined?"u":typeof fact==="string"?"s"+fact:"j"+JSON.stringify(fact);
const factOf=text=>text[0]==="u"?undefined:text[0]==="s"?text.slice(1):JSON.parse(text.slice(1));
const index=(length,at)=>{const value=at<0?length+at:at;return value>=0&&value<length?value:-1;};

class ColumnV1{
 constructor(strings,width,ids){this.strings=strings;this.width=width;this.ids=ids;}
 get length(){return this.ids.length/this.width;}
 residentBytes(){return this.ids.byteLength;}
 row(at){throw new Error("abstract");}
 at(position){const at=index(this.length,position);return at<0?undefined:this.row(at);}
 *[Symbol.iterator](){const length=this.length;for(let at=0;at<length;at++)yield this.row(at);}
 toJSON(){const length=this.length,out=new Array(length);for(let at=0;at<length;at++)out[at]=this.row(at);return out;}
}
class StringColumnV1 extends ColumnV1{row(at){return this.strings.at(this.ids[at]);}}
class PairColumnV1 extends ColumnV1{row(at){return[this.strings.at(this.ids[at*2]),this.strings.at(this.ids[at*2+1])];}}
class TypedColumnV1 extends ColumnV1{row(at){const ids=this.ids,base=at*3;return[this.strings.at(ids[base]),this.strings.at(ids[base+1]),factOf(this.strings.at(ids[base+2]))];}}

const stringColumnV1=(strings,list)=>{const ids=new Uint32Array(list.length);for(let at=0;at<list.length;at++)ids[at]=strings.intern(list[at]);return new StringColumnV1(strings,1,ids);};
const pairColumnV1=(strings,pairs)=>{const ids=new Uint32Array(pairs.length*2);for(let at=0;at<pairs.length;at++){ids[at*2]=strings.intern(pairs[at][0]);ids[at*2+1]=strings.intern(pairs[at][1]);}return new PairColumnV1(strings,2,ids);};
const typedColumnV1=(strings,rows)=>{const ids=new Uint32Array(rows.length*3);for(let at=0;at<rows.length;at++){const[kind,path,fact]=rows[at];ids[at*3]=strings.intern(kind);ids[at*3+1]=strings.intern(path);ids[at*3+2]=strings.intern(factText(fact));}return new TypedColumnV1(strings,3,ids);};

class WitnessV1{
 constructor(source,strings){
  this.paths=stringColumnV1(strings,source.paths);this.tuples=stringColumnV1(strings,source.tuples);this.typed=typedColumnV1(strings,source.typed);this.code=pairColumnV1(strings,source.code??[]);this.live=stringColumnV1(strings,source.live);
  if(source.base!==undefined)this.base=source.base;
 }
 residentBytes(){return this.paths.residentBytes()+this.tuples.residentBytes()+this.typed.residentBytes()+this.live.residentBytes()+this.code.residentBytes();}
}

/** 🧱 The columnar form of one witness; `base` (a witness of the same graph) stays a reference, so the shared layers of a graph are stored once. A value that is not a plain witness comes back unchanged. */
export function columnarWitnessV1(witness,strings){
 if(witness===null||typeof witness!=="object"||witness instanceof WitnessV1)return witness;
 if(!Array.isArray(witness.paths)||!Array.isArray(witness.tuples)||!Array.isArray(witness.typed)||!Array.isArray(witness.live)||!(witness.code===undefined||Array.isArray(witness.code)))return witness;
 return Object.freeze(new WitnessV1(witness,strings));
}
