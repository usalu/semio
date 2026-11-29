/** 🔤️ One token of Rust source: an identifier, a punctuation character, a string, a number, a lifetime or a character literal, with its 1-based line. Comments and white space are no tokens. */
export type RustTokenV1=Readonly<{kind:"id"|"p"|"str"|"num"|"life"|"chr";text:string;line:number}>;
/** 🧩️ A `#[derive(..Mutations..)]` type: its keys and values of `#[mutations(..)]` in source order, and the variants of an enum. */
export type RustAggregateV1=Readonly<{name:string;kind:string;line:number;keys:readonly string[];values:Readonly<Record<string,string>>;variants:readonly Readonly<{name:string;line:number}>[]}>;

const IDENTIFIER=/[\p{L}_][\p{L}\p{N}_]*/uy,NUMBER=/[0-9][0-9A-Za-z_.]*/uy,RAW=/b?r(#*)"/uy,CHARACTER=/'(\\.[^']*|[^\\'])'/uy,LIFETIME=/'[\p{L}_][\p{L}\p{N}_]*/uy;
const OPEN="([{",CLOSE=")]}";
const at=(pattern:RegExp,text:string,index:number):RegExpExecArray|null=>{pattern.lastIndex=index;return pattern.exec(text);};

/** 🔤️ Tokenizes Rust source: nested block comments, line comments, string, raw string and byte string literals, character literals against lifetimes. The forms are exact for the attribute and item shapes the derives accept. */
export function rustTokensV1(text:string):readonly RustTokenV1[]{
 const out:RustTokenV1[]=[],size=text.length;let index=0,line=1;
 const push=(kind:RustTokenV1["kind"],end:number):void=>{const value=text.slice(index,end);out.push({kind,text:value,line});for(const character of value)if(character==="\n")line++;index=end;};
 while(index<size){
  const character=text[index]!;
  if(character==="\n"){line++;index++;}
  else if(/\s/u.test(character))index++;
  else if(text.startsWith("//",index)){const end=text.indexOf("\n",index);index=end<0?size:end;}
  else if(text.startsWith("/*",index)){
   let depth=1;index+=2;
   while(index<size&&depth>0){
    if(text.startsWith("/*",index)){depth++;index+=2;}
    else if(text.startsWith("*/",index)){depth--;index+=2;}
    else{if(text[index]==="\n")line++;index++;}
   }
  }
  else if((character==="r"||character==="b")&&at(RAW,text,index)){
   const match=at(RAW,text,index)!,close='"'+match[1],end=text.indexOf(close,index+match[0].length);
   push("str",end<0?size:end+close.length);
  }
  else if(character==='"'||text.startsWith('b"',index)){
   let end=index+(character==='"'?1:2);
   while(end<size&&text[end]!=='"')end+=text[end]==="\\"?2:1;
   push("str",Math.min(end+1,size));
  }
  else if(character==="'"){
   const literal=at(CHARACTER,text,index),lifetime=literal===null?at(LIFETIME,text,index):null;
   if(literal!==null)push("chr",index+literal[0].length);
   else if(lifetime!==null)push("life",index+lifetime[0].length);
   else push("p",index+1);
  }
  else{
   const word=at(IDENTIFIER,text,index);
   if(word!==null)push("id",index+word[0].length);
   else{const digits=at(NUMBER,text,index);if(digits!==null)push("num",index+digits[0].length);else push("p",index+1);}
  }
 }
 return out;
}

const isOpen=(token:RustTokenV1|undefined):boolean=>token?.kind==="p"&&OPEN.includes(token.text);
const isClose=(token:RustTokenV1|undefined):boolean=>token?.kind==="p"&&CLOSE.includes(token.text);
const isPunct=(token:RustTokenV1|undefined,text:string):boolean=>token?.kind==="p"&&token.text===text;

/** 🔗️ The index of the token that closes the group opened at `index` (the last token when it never closes). */
export function rustCloseV1(tokens:readonly RustTokenV1[],index:number):number{
 let depth=0;
 for(let at=index;at<tokens.length;at++){
  if(isOpen(tokens[at]))depth++;
  else if(isClose(tokens[at])&&--depth===0)return at;
 }
 return tokens.length-1;
}

/** ✂️ The comma separated parts between two token indices, split at depth zero only. */
export function rustSplitV1(tokens:readonly RustTokenV1[],from:number,to:number):readonly (readonly RustTokenV1[])[]{
 const parts:RustTokenV1[][]=[];let current:RustTokenV1[]=[],depth=0;
 for(const token of tokens.slice(from,to)){
  if(isOpen(token))depth++;
  if(isClose(token))depth--;
  if(isPunct(token,",")&&depth===0){parts.push(current);current=[];}else current.push(token);
 }
 if(current.length)parts.push(current);
 return parts;
}

const skipAttributes=(tokens:readonly RustTokenV1[],from:number):number=>{
 let at=from;
 while(isPunct(tokens[at],"#")&&isPunct(tokens[at+1],"["))at=rustCloseV1(tokens,at+1)+1;
 return at;
};

/** 🧭️ Every `#[derive(..Mutations..)]` type of the tokens with its `#[mutations(..)]` keys and values and, for an enum, its variants. Variants are the depth-zero comma parts of the body that are not only attributes. */
export function rustAggregatesV1(tokens:readonly RustTokenV1[],derive:string,attribute:string):readonly RustAggregateV1[]{
 const found:RustAggregateV1[]=[];let index=0;
 while(index<tokens.length){
  if(!(isPunct(tokens[index],"#")&&isPunct(tokens[index+1],"["))){index++;continue;}
  const attributes:(readonly RustTokenV1[])[]=[];
  while(isPunct(tokens[index],"#")&&isPunct(tokens[index+1],"[")){const end=rustCloseV1(tokens,index+1);attributes.push(tokens.slice(index+2,end));index=end+1;}
  let cursor=index;
  while(cursor<tokens.length&&["pub","(","crate","super","in",")","self"].includes(tokens[cursor]!.text))cursor++;
  const keyword=tokens[cursor],name=tokens[cursor+1];
  if(keyword===undefined||name===undefined||keyword.kind!=="id"||!["enum","struct"].includes(keyword.text))continue;
  let derived=false;const keys:string[]=[],values:Record<string,string>={};
  for(const parts of attributes){
   if(parts[0]?.text==="derive"&&parts.slice(1).some(token=>token.kind==="id"&&token.text===derive))derived=true;
   if(parts[0]?.text===attribute&&isPunct(parts[1],"(")){
    const end=rustCloseV1(parts,1);
    for(const part of rustSplitV1(parts,2,end))if(part[0]?.kind==="id"){keys.push(part[0].text);values[part[0].text]=part.slice(2).map(token=>token.text).join("");}
   }
  }
  if(!derived)continue;
  const variants:{name:string;line:number}[]=[];
  let open=cursor+2;
  while(open<tokens.length&&!isPunct(tokens[open],"{")&&!isPunct(tokens[open],";"))open++;
  if(keyword.text==="enum"&&isPunct(tokens[open],"{")){
   const close=rustCloseV1(tokens,open);
   for(const part of rustSplitV1(tokens,open+1,close)){const first=skipAttributes(part,0);if(first<part.length&&part[first]!==undefined)variants.push({name:part[first]!.text,line:part[first]!.line});}
  }
  found.push({name:name.text,kind:keyword.text,line:name.line,keys,values,variants});
 }
 return found;
}

/** 🔥️ The hot-value identifiers that stand in a type position: the body of every `struct`, `enum` and `union` and the right side of every `type` alias, at any depth. Function bodies, comments and string contents are no type positions; a `>` after `-` closes no generic. */
export function rustHotTypesV1(tokens:readonly RustTokenV1[],hot:ReadonlySet<string>,keywords:readonly string[]):ReadonlySet<string>{
 const found=new Set<string>();let index=0;
 const collect=(from:number,to:number):void=>{for(let at=from;at<=to&&at<tokens.length;at++){const token=tokens[at]!;if(token.kind==="id"&&hot.has(token.text))found.add(token.text);}};
 while(index<tokens.length){
  const token=tokens[index]!,next=tokens[index+1];
  if(token.kind!=="id"||!keywords.includes(token.text)||next?.kind!=="id"){index++;continue;}
  let depth=0,end=index+2;
  for(;end<tokens.length;end++){
   const current=tokens[end]!;
   if(isPunct(current,"<"))depth++;
   else if(isPunct(current,">")&&depth>0&&!isPunct(tokens[end-1],"-"))depth--;
   else if(depth===0&&current.kind==="p"&&(current.text===";"||token.text!=="type"&&(current.text==="("||current.text==="{")))break;
  }
  if(token.text==="type")collect(index+2,end);
  else if(end<tokens.length&&!isPunct(tokens[end],";"))collect(end,rustCloseV1(tokens,end));
  index=end+1;
 }
 return found;
}
