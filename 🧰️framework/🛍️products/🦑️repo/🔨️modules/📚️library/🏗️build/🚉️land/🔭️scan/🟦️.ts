/** 🔭️ Reads the module specifiers of a source without loading anything: the scanner of the dangling-import gate, the recheck scope and the tool image of a landing. It depends on nothing, so the image can read it before it holds any other module of the tool. */
const REGEX_PRECEDERS=new Set([..."(,=:[!&|?{};+-*%<>~^","return","typeof","case","do","else","in","of","void","delete","throw","new","yield","await"]);
export type TokenV1=readonly ["str"|"word"|"punct"|"num",string];
const isWordStart=(c:string):boolean=>/[\p{L}_$]/u.test(c)||c.charCodeAt(0)>127,isWordPart=(c:string):boolean=>/[\p{L}\p{N}_$]/u.test(c)||c.charCodeAt(0)>127;

/** 🔤️ Tokenizes a TypeScript or JavaScript source into words, punctuation and string literals (a template literal without substitutions is a string literal, so `import(`../x.ts`)` is seen); comments, template text with substitutions and regular expressions are skipped, so fixtures and `toContain("import …")` never count as imports. */
export function landScanV1(text:string):readonly TokenV1[]{
 const n=text.length,out:TokenV1[]=[],braces:string[]=[];let i=0;
 const template=(resume=false):"expr"|undefined=>{
  if(!resume)i++;
  while(i<n){const c=text[i]!;if(c==="\\")i+=2;else if(c==="`"){i++;return undefined;}else if(c==="$"&&text[i+1]==="{"){i+=2;braces.push("t");return "expr";}else i++;}
  return undefined;
 };
 const regexAllowed=():boolean=>{if(!out.length)return true;const [kind,value]=out[out.length-1]!;if(kind==="str"||kind==="num")return false;if(kind==="word")return REGEX_PRECEDERS.has(value);return ![")","]","}"].includes(value);};
 while(i<n){
  const c=text[i]!;
  if(" \t\r\n".includes(c))i++;
  else if(text.startsWith("//",i)){const j=text.indexOf("\n",i);i=j<0?n:j;}
  else if(text.startsWith("/*",i)){const j=text.indexOf("*/",i+2);i=j<0?n:j+2;}
  else if(c==="\""||c==="'"){let j=i+1;while(j<n&&text[j]!==c&&text[j]!=="\n")j+=text[j]==="\\"?2:1;out.push(["str",decode(text.slice(i+1,j))]);i=j+1;}
  else if(c==="`"){const begin=i+1;if(template()==="expr")out.push(["punct","${"]);else if(text[i-1]==="`"&&i-1>=begin)out.push(["str",decode(text.slice(begin,i-1))]);}
  else if(c==="{"){braces.push("b");out.push(["punct",c]);i++;}
  else if(c==="}"){if(braces.length&&braces.pop()==="t"){out.push(["punct","}"]);i++;if(template(true)==="expr")out.push(["punct","${"]);}else{out.push(["punct",c]);i++;}}
  else if(c==="/"&&regexAllowed()){let j=i+1,inClass=false;while(j<n&&text[j]!=="\n"){if(text[j]==="\\"){j+=2;continue;}if(text[j]==="[")inClass=true;else if(text[j]==="]")inClass=false;else if(text[j]==="/"&&!inClass)break;j++;}i=j+1;while(i<n&&/\p{L}/u.test(text[i]!))i++;out.push(["num","regex"]);}
  else if(isWordStart(c)){let j=i;while(j<n&&isWordPart(text[j]!))j++;out.push(["word",text.slice(i,j)]);i=j;}
  else if(c>="0"&&c<="9"){let j=i;while(j<n&&(/[\p{L}\p{N}]/u.test(text[j]!)||text[j]==="."||text[j]==="_"))j++;out.push(["num",text.slice(i,j)]);i=j;}
  else{out.push(["punct",c]);i++;}
 }
 return out;
}
const decode=(value:string):string=>value.includes("\\")?value.replace(/\\u\{([0-9a-fA-F]+)\}|\\u([0-9a-fA-F]{4})|\\x([0-9a-fA-F]{2})|\\([\s\S])/gu,(_all,brace,unit,byte,char)=>{const code=brace??unit??byte;return code?String.fromCodePoint(parseInt(code,16)):char==="n"?"\n":char==="t"?"\t":char;}):value;

/** 🔗️ The relative module specifiers a source really imports (static import, export-from, dynamic `import()`, `require()`); with `bare` every specifier, package names and aliases included. */
export function landSpecifiersV1(text:string,bare:boolean=false):readonly string[]{
 const tokens=landScanV1(text),found:string[]=[];
 tokens.forEach(([kind,value],index)=>{
  if(kind!=="str"||!(bare||value.startsWith("./")||value.startsWith("../")))return;
  const last=tokens[index-1],operator=tokens[index-2],before=tokens[index-3]?.[1],after=tokens[index+1]?.[1];
  if(last?.[1]==="("){
   if(operator?.[0]==="word"&&(operator[1]==="import"||operator[1]==="require")&&before!=="."&&(after===")"||after===","))found.push(value);
  }else if(last?.[0]==="word"&&(last[1]==="from"||last[1]==="import")&&operator?.[1]!==".")found.push(value);
 });
 return found;
}
