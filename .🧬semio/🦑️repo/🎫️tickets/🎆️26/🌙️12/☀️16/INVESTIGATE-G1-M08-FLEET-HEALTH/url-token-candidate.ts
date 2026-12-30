type Token=Readonly<{kind:"word"|"string"|"punct"|"other";value:string}>;
const identifierStart=/[$_\p{ID_Start}]/u,identifierPart=/[$_\u200c\u200d\p{ID_Continue}]/u;
const expressionWords=new Set(["return","throw","case","delete","void","typeof","new","in","of","yield","await","else","do","instanceof"]);
const controlWords=new Set(["if","while","for","with","switch","catch"]);

/** 🧪️ Prototypes literal module URL discovery for the ticket fixtures. */
export function literalUrlReads(source:string):string[]{
 const text=[...source],tokens:Token[]=[],controls:{control:boolean;functionBody?:{declaration:boolean;started:boolean;ready:boolean}}[]=[],pending:{kind:string;declaration:boolean;started:boolean;ready:boolean;level:number}[]=[];let at=0,regexp=true,last="";
 const emit=(kind:Token["kind"],value:string,allows:boolean)=>{tokens.push({kind,value});last=value;regexp=allows;};
 const quoted=():string=>{
  const start=at,quote=text[at++]!;let value="";
  while(at<text.length){
   let c=text[at++]!;if(c===quote)return value;
   if(c!=="\\"){value+=c;continue;}
   c=text[at++]??"";if(c==="\n")continue;if(c==="\r"){if(text[at]==="\n")at++;continue;}
   const simple:Record<string,string>={n:"\n",r:"\r",t:"\t",b:"\b",f:"\f",v:"\v","0":"\0"};
   if(c==="x"||c==="u"){
    let hex="";if(c==="u"&&text[at]==="{"){at++;while(at<text.length&&text[at]!=="}")hex+=text[at++];at++;}else{const count=c==="x"?2:4;for(let i=0;i<count;i++)hex+=text[at++]??"";}
    if(!/^[0-9a-f]+$/iu.test(hex))throw Error("invalid string escape");value+=String.fromCodePoint(parseInt(hex,16));
   }else value+=simple[c]??c;
  }
  throw Error("unterminated string at "+start);
 };
 const scan=(expression=false):void=>{
  let depth=0;const blocks:{body:boolean;after:boolean}[]=[];
  while(at<text.length){
   const c=text[at]!,next=text[at+1];
   if(/\s/u.test(c)){at++;continue;}
   if(c==="/"&&next==="/"){at+=2;while(at<text.length&&text[at]!=="\n"&&text[at]!=="\r")at++;continue;}
   if(c==="/"&&next==="*"){at+=2;while(at<text.length&&!(text[at]==="*"&&text[at+1]==="/"))at++;at+=2;continue;}
   if(c==="\""||c==="'"){emit("string",quoted(),false);continue;}
   if(c==="`"){
    at++;emit("other","template",false);
    while(at<text.length){
     if(text[at]==="\\"){at+=2;continue;}
     if(text[at]==="`"){at++;break;}
     if(text[at]==="$"&&text[at+1]==="{"){at+=2;emit("punct","${",true);scan(true);emit("other","template",false);continue;}
     at++;
    }
    emit("other","template",false);continue;
   }
   if(c==="/"&&regexp){
    at++;let characterClass=false;
    while(at<text.length){const value=text[at++]!;if(value==="\\"){at++;continue;}if(value==="[")characterClass=true;else if(value==="]")characterClass=false;else if(value==="/"&&!characterClass)break;}
    while(at<text.length&&identifierPart.test(text[at]!))at++;
    emit("other","regex",false);continue;
   }
   if(identifierStart.test(c)){let value=c;at++;while(at<text.length&&identifierPart.test(text[at]!))value+=text[at++];if(value==="function"||value==="class"){const preceding=last==="async"?tokens.at(-2)?.value??"":last;pending.push({kind:value,declaration:["",";","{","}","export","default"].includes(preceding),started:false,ready:value==="class",level:controls.length});}emit("word",value,expressionWords.has(value));continue;}
   if(/[0-9]/u.test(c)){at++;while(at<text.length&&/[\p{ID_Continue}.]/u.test(text[at]!))at++;emit("other","number",false);continue;}
   at++;
   if(c==="{"){depth++;const item=pending.at(-1),declaration=item?.ready===true&&item.level===controls.length?pending.pop()?.declaration:undefined,label=last===":"&&(blocks.at(-1)?.body??true)&&tokens.at(-2)?.kind==="word"&&[undefined,";","}","{"].includes(tokens.at(-3)?.value),statement=last===")"&&regexp||["else","try","finally","do","",";"].includes(last)||label;blocks.push({body:declaration!==undefined||statement,after:declaration??statement});emit("punct",c,true);continue;}
   if(c==="}"){if(expression&&depth===0)return;depth--;emit("punct",c,blocks.pop()?.after??false);continue;}
   if(c==="("){const item=pending.at(-1),functionBody=item?.kind==="function"&&!item.started?item:undefined;if(functionBody)functionBody.started=true;controls.push({control:controlWords.has(last),functionBody});emit("punct",c,true);continue;}
   if(c===")"){const frame=controls.pop();if(frame?.functionBody)frame.functionBody.ready=true;emit("punct",c,frame?.control??false);continue;}
   emit("punct",c,!/[\])]/u.test(c));
  }
 };
 scan();const reads:string[]=[];
 for(let i=0;i<tokens.length;i++){if(tokens[i]?.kind!=="word"||tokens[i]?.value!=="new")continue;let j=i+1,wrapped=0;while(tokens[j]?.value==="("){wrapped++;j++;}if(tokens[j]?.kind!=="word"||tokens[j++]?.value!=="URL")continue;while(wrapped>0&&tokens[j]?.value===")"){wrapped--;j++;}if(wrapped===0&&tokens[j]?.value==="("&&tokens[j+1]?.kind==="string"&&(tokens[j+2]?.value===","||tokens[j+2]?.value===")"))reads.push(tokens[j+1]!.value);}
 return reads;
}
