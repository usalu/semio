/** ✋️ Which reads of an object are written to the access ledger: the first one, and the next one after `windowMs`. */
export type CasTouchThrottleV1=Readonly<{admit(key:string,atMs:number):boolean;size():number}>;

/** 🧮️ How many objects one generation remembers; two generations bound the memory (about 27 MB when both are full, measured at 200 bytes an object). */
export const CAS_TOUCH_GENERATION_V1=65536;

/** ✋️ Opens a throttle that keeps its window however many objects are read. It holds two generations: a new one begins when the current one is as old as the window or holds `maximum` objects, and the one before the last is dropped. So nothing younger than the window is forgotten unless more than `maximum` different objects are read within it, and then only the oldest. One table that is emptied when it is full forgot everything every two seconds on a server with 2,000 reads a second, and every repeated read cost an append of a whole memory page.
 * @see ./🧪️tests/🔣️.json
 * @see ./🧪️tests/🐍️.py */
export function createCasTouchThrottleV1(windowMs:number,maximum:number=CAS_TOUCH_GENERATION_V1):CasTouchThrottleV1{
 let young=new Map<string,number>(),old=new Map<string,number>(),began:number|undefined;
 return Object.freeze({
  admit(key,atMs){
   const last=young.get(key)??old.get(key);
   if(last!==undefined&&atMs-last<windowMs)return false;
   if(began===undefined)began=atMs;
   else if(young.size>=maximum||atMs-began>=windowMs){old=young;young=new Map();began=atMs;}
   young.set(key,atMs);
   return true;
  },
  size:()=>young.size+old.size,
 });
}
