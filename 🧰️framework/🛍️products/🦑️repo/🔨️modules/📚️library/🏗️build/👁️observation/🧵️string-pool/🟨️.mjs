/** 🧵️ A table of shared strings bounded by the characters it holds (not by its entries): a table that keeps a string alive after the last witness dropped it is a leak the size of the longest walk, so over `maximumCharacters` it empties itself and later strings start a new generation; what was handed out stays valid, only the sharing across the generations ends.
 * @see ./🧪️tests/🟦️.ts */
export function createStringPoolV1(maximumCharacters){
 const table=new Map();let characters=0;
 return{
  share(text){
   if(typeof text!=="string")return text;
   const known=table.get(text);if(known!==undefined)return known;
   if(characters+text.length>maximumCharacters){table.clear();characters=0;}
   table.set(text,text);characters+=text.length;return text;
  },
  get size(){return table.size;},
  clear(){table.clear();characters=0;},
  stats(){return{entries:table.size,characters};},
 };
}
