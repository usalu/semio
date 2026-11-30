import sys
p=sys.argv[1]
s=open(p,encoding="utf8").read()
a=s.index("/** ✂️ Removes comments")
b=s.index("/** 🔎️ Names the runner")
new='''/** 🔬️ What a scan of a source reads: the code (comments and the text of strings and templates removed, the code of a template substitution kept), the text of its comments and its static import statements (`import … from "x"`, `import "x"`) as written. A string, a template or a comment that merely contains the words of an import is none of them. */
export type TestFileScanV1=Readonly<{code:string;comments:readonly string[];imports:readonly string[]}>;

const identifier=/[\\w$]/u;

/** ✂️ Scans a source once and tells code, comments and real import statements apart, so that no rule reads a fixture string or a comment as an import or as DOM code. */
export function testFileScanV1(text:string):TestFileScanV1{
 const out:string[]=[],comments:string[]=[],imports:string[]=[],length=text.length;
 let at=0;
 const skip=(from:number):number=>{
  let at=from;
  for(;;){
   while(at<length&&/\\s/u.test(text[at]!))at++;
   if(text.startsWith("/*",at)){const end=text.indexOf("*/",at+2);at=end<0?length:end+2;}
   else if(text.startsWith("//",at)){const end=text.indexOf("\\n",at);at=end<0?length:end;}
   else return at;
  }
 };
 const statement=(from:number):string|undefined=>{
  let head=skip(from+6);
  if(text[head]==="("||text[head]===".")return undefined;
  while(head<length&&text[head]!=="\\""&&text[head]!=="'"&&text[head]!==";"&&text[head]!=="`"){const next=skip(head);head=next>head?next:head+1;}
  const quote=text[head];
  if(quote!=="\\""&&quote!=="'")return undefined;
  let end=head+1;
  while(end<length&&text[end]!==quote&&text[end]!=="\\n")end+=text[end]==="\\\\"?2:1;
  return text[end]===quote?text.slice(from,end+1):undefined;
 };
 while(at<length){
  const char=text[at]!;
  if(text.startsWith("//",at)){const end=text.indexOf("\\n",at);comments.push(text.slice(at,end<0?length:end));at=end<0?length:end;}
  else if(text.startsWith("/*",at)){const end=text.indexOf("*/",at+2);comments.push(text.slice(at,end<0?length:end+2));at=end<0?length:end+2;}
  else if(char==="\\""||char==="'"){let end=at+1;while(end<length&&text[end]!==char&&text[end]!=="\\n")end+=text[end]==="\\\\"?2:1;out.push(char+char);at=end+1;}
  else if(char==="`"){
   let end=at+1;const body:string[]=[];
   while(end<length&&text[end]!=="`"){
    if(text[end]==="\\\\"){end+=2;continue;}
    if(text.startsWith("${",end)){let depth=1,close=end+2;while(close<length&&depth>0){if(text[close]==="{")depth++;if(text[close]==="}")depth--;close++;}body.push(" "+text.slice(end+2,close-1)+" ");end=close;continue;}
    end++;
   }
   out.push("``"+body.join(""));at=end+1;
  }
  else{
   if(char==="i"&&text.startsWith("import",at)&&!identifier.test(text[at-1]??" ")&&text[at-1]!=="."&&!identifier.test(text[at+6]??" ")){const found=statement(at);if(found!==undefined)imports.push(found);}
   out.push(char);at++;
  }
 }
 return Object.freeze({code:out.join(""),comments:Object.freeze(comments),imports:Object.freeze(imports)});
}

/** ✂️ Removes comments and the text of strings and templates from a source (the code of a template substitution stays), so that only code is read for the DOM globals it uses. */
export function testFileCodeV1(text:string):string{return testFileScanV1(text).code;}

/** 🔬️ Reads what the source of a Vitest file needs: `browser` when it declares a browser provider, `dom` when it declares a DOM environment, imports a testing library, jsdom or happy-dom (the patterns read its comments, its import statements and its code, never the text of a string), or its code (comments and string text removed, `typeof` guards removed) uses a DOM-only global, `plain` otherwise. The only judge of an unowned Vitest file.
 * @see ../🔣️.json */
export function testFileSourceKindV1(text:string,sources:Sources):TestFileSourceKindV1{
 const scan=testFileScanV1(text),read=[...scan.comments,...scan.imports,scan.code].join("\\n");
 if(compiled(sources.browser).test(read))return "browser";
 if(compiled(sources.dom).test(read))return "dom";
 return new RegExp(sources.globals,"u").test(scan.code.replace(new RegExp(sources.guard,"gu"),""))?"dom":"plain";
}

'''
s=s[:a]+new+s[b:]
old=s[s.index("/** 🔎️ Names the runner"):s.index("/** 🧾️ Reads the facts")]
new2='''/** 🔎️ Names the runner a source imports a test API from: a real import statement of the source (never a string, a template or a comment that spells one) that one of the import patterns of its runner row matches; the literal `markers` of the row only skip the pattern for a source that cannot match. `both` when it imports two runners and `none` for any other source. */
export function testFileImportedRunnerV1(text:string,rules:Pick<TestFilePolicyV1,"runners">):TestFileRunnerIdV1|"both"|"none"{
 const statements=testFileScanV1(text).imports.join(";\\n");
 const found=rules.runners.filter(runner=>runner.imports.length>0&&((runner as {markers?:readonly string[]}).markers??[""]).some(marker=>statements.includes(marker))&&compiled(runner.imports).test(statements));
 return found.length===0?"none":found.length===1?found[0]!.id:"both";
}

'''
s=s.replace(old,new2)
open(p,"w",encoding="utf8").write(s)
