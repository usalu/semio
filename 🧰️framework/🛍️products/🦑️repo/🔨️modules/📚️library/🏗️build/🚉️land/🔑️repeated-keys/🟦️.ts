/** 🔑️ A key that one object of a JSON text names more than once: every parser keeps the last one silently, so the others are lost without a word.
 * @see https://www.rfc-editor.org/rfc/rfc8259#section-4 */
export type LandRepeatedKeyV1=Readonly<{key:string;first:number;line:number}>;

/** 🔎️ Every repeated key with the line of its first and of the repeating mention; none when the text does not parse, which other checks name. */
export function landRepeatedKeysV1(text:string):readonly LandRepeatedKeyV1[]{
 try{JSON.parse(text);}catch{return [];}
 const open:(Map<string,number>|null)[]=[],found:LandRepeatedKeyV1[]=[],tokens=[...text.matchAll(/"(?:[^"\\]|\\.)*"|[{}[\]:\n]/gu)].map(match=>match[0]),next=(at:number):string|undefined=>{let after=at+1;while(tokens[after]==="\n")after++;return tokens[after];};
 let line=1;
 for(const [at,token] of tokens.entries()){
  if(token==="\n")line++;
  else if(token==="{")open.push(new Map());
  else if(token==="[")open.push(null);
  else if(token==="}"||token==="]")open.pop();
  else if(token.startsWith('"')&&next(at)===":"){const seen=open.at(-1)!,key=JSON.parse(token) as string,first=seen.get(key);if(first===undefined)seen.set(key,line);else found.push({key,first,line});}
 }
 return found;
}
