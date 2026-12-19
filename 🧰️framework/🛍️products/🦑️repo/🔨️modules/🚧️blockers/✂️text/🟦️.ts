/** ✂️ Well-formed text for the blocker log: cutting by code point and refusing lone surrogates, the TypeScript twin of `🦀️.rs` and `🐍️.py`. A JavaScript string counts UTF-16 code units, so `slice` can split an emoji pair; a lone surrogate encodes as `\ud83d` in JSON, which the native store rejects and so breaks every blocker command.
 * @see ./🧪️vectors.json
 * @see https://www.rfc-editor.org/rfc/rfc8259#section-8.2 */

/** ✂️ The first `maximum` code points of a text, never splitting a surrogate pair. */
export function cutCodePoints(text:string,maximum:number):string{
 let end=0,count=0;
 for(const character of text){if(count>=maximum)break;end+=character.length;count++;}
 return text.slice(0,end);
}

/** 🧼️ A text with every lone surrogate replaced by U+FFFD. */
export const wellFormed=(text:string):string=>text.toWellFormed();

/** 🔎️ The index of the first lone surrogate escape (`\ud83d` not followed by a low escape, or a low escape not preceded by a high one) in encoded JSON text, or -1; an escaped backslash is skipped. */
export function loneSurrogateEscape(encoded:string):number{
 const unit=(at:number):number=>encoded[at]==="\\"&&encoded[at+1]==="u"&&/^[0-9a-fA-F]{4}$/u.test(encoded.slice(at+2,at+6))?Number.parseInt(encoded.slice(at+2,at+6),16):-1;
 for(let at=0;at<encoded.length;){
  if(encoded[at]!=="\\"){at++;continue;}
  const code=unit(at);
  if(code>=0xd800&&code<=0xdbff){const next=unit(at+6);if(next>=0xdc00&&next<=0xdfff){at+=12;continue;}return at;}
  if(code>=0xdc00&&code<=0xdfff)return at;
  at+=code>=0?6:2;
 }
 return -1;
}

/** ✅️ Whether encoded JSON text, as written to a log line, carries no lone surrogate, raw or escaped. */
export const wellFormedJson=(encoded:string):boolean=>encoded.isWellFormed()&&loneSurrogateEscape(encoded)<0;
