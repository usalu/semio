import {expect,test} from "bun:test";

function oldModel(text:string){
 const chars=[...text],rows:{value:string;quoted:boolean}[][]=[];let fields:{value:string;quoted:boolean}[]=[],value="",quoted=false,inQuotes=false;
 const field=()=>{fields.push({value,quoted});value="";quoted=false;},record=()=>{field();rows.push(fields);fields=[];};
 for(let i=0;i<chars.length;i++){const ch=chars[i]!;if(inQuotes){if(ch==='"'){if(chars[i+1]==='"'){i++;value+='"';}else inQuotes=false;}else value+=ch;continue;}if(ch==='"'){inQuotes=true;quoted=true;}else if(ch===',')field();else if(ch==='\r'){if(chars[i+1]==='\n')i++;record();}else if(ch==='\n')record();else value+=ch;}
 if(value!==""||quoted||fields.length)record();return rows;
}

function cursorModel(text:string,grant:number){
 const input=new TextEncoder().encode(text),rows:{value:string;quoted:boolean}[][]=[];let fields:{value:string;quoted:boolean}[]=[],current:number[]=[],quoted=false,inQuotes=false,pending=false,skipLf=false;
 const field=()=>{fields.push({value:new TextDecoder().decode(Uint8Array.from(current)),quoted});current=[];quoted=false;},record=()=>{field();rows.push(fields);fields=[];};
 for(let start=0;start<input.length;start+=grant)for(const byte of input.subarray(start,start+grant)){
  if(skipLf){skipLf=false;if(byte===10)continue;}
  if(pending){pending=false;if(byte===34){current.push(byte);continue;}inQuotes=false;}
  if(inQuotes){if(byte===34)pending=true;else current.push(byte);continue;}
  if(byte===34){inQuotes=true;quoted=true;}else if(byte===44)field();else if(byte===13){record();skipLf=true;}else if(byte===10)record();else current.push(byte);
 }
 if(current.length||quoted||fields.length)record();return rows;
}

test("byte-state model preserves the old grammar on all short boundary combinations",()=>{
 const alphabet=["a",",","\r","\n",'"',"é"];let checked=0;
 const visit=(text:string,depth:number)=>{for(const grant of [1,2,3]){expect(cursorModel(text,grant),JSON.stringify({text,grant})).toEqual(oldModel(text));checked++;}if(depth)for(const ch of alphabet)visit(text+ch,depth-1);};
 visit("",5);expect(checked).toBe(27993);
});
