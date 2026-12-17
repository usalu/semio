import {createHash} from "node:crypto";

const STOP_WORDS=new Set(["and","are","but","can","cannot","did","does","for","from","got","has","have","its","not","that","the","then","there","they","this","was","were","when","which","while","will","with","after","before","into","than"]);

/** 🔀️ Orders two strings by their UTF-8 bytes, the order Rust sorts strings in. */
export const byBytes=(left:string,right:string):number=>Buffer.compare(Buffer.from(left),Buffer.from(right));

/** 🧮️ The sorted, deduplicated tokens of a text: lowercase alphanumeric runs of three characters or more that are no stop word. @see https://en.wikipedia.org/wiki/Jaccard_index */
export function tokens(text:string):string[]{
 const found=text.toLowerCase().split(/[^\p{Alphabetic}\p{N}]+/u).filter(token=>[...token].length>=3&&!STOP_WORDS.has(token));
 return [...new Set(found)].sort(byBytes);
}

/** 🧼️ The normalized form of a text: its tokens joined by one space. */
export const normalize=(text:string):string=>tokens(text).join(" ");

/** 🔐️ `sha256(category \n normalized(area) \n normalized(summary))` as lowercase hex. */
export const fingerprint=(category:string,area:string,summary:string):string=>createHash("sha256").update(`${category}\n${normalize(area)}\n${normalize(summary)}`).digest("hex");

/** 📏️ The Jaccard index of two token sets; zero when both are empty. */
export function jaccard(left:readonly string[],right:readonly string[]):number{
 const other=new Set(right),shared=left.filter(token=>other.has(token)).length,union=left.length+right.length-shared;
 return union===0?0:shared/union;
}
