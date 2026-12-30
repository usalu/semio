export function createHeldProgressFilter(isControl:(line:string)=>boolean,maximum:number) {
  const prefix="[script] {";
  let mode:"probe"|"pass"|"candidate"="probe",probe="",parts:string[]=[],size=0;
  const add=(part:string)=>{size+=Buffer.byteLength(part,"utf8");if(size>maximum)throw Error("Progress candidate limit exceeded");parts.push(part);};
  const finishCandidate=(newline:boolean):string=>{
    const value=parts.join(""),row=(newline?value.slice(0,-1):value).replace(/\r$/u,"");
    const result=isControl(row)?"":value;parts=[];size=0;mode="probe";return result;
  };
  const push=(text:string):string=>{
    const output:string[]=[];let start=0;
    while(start<text.length){
      const at=text.indexOf("\n",start),newline=at>=0,end=newline?at+1:text.length,segment=text.slice(start,end);start=end;
      if(mode==="pass"){output.push(segment);if(newline)mode="probe";continue;}
      if(mode==="probe"){
        const value=probe+segment;probe="";
        if(!newline&&prefix.startsWith(value)){probe=value;continue;}
        if(!value.startsWith(prefix)){output.push(value);mode=newline?"probe":"pass";continue;}
        mode="candidate";add(value);
      }else add(segment);
      if(newline)output.push(finishCandidate(true));
    }
    return output.join("");
  };
  const finish=()=>{if(mode==="candidate")return finishCandidate(false);const value=probe;probe="";mode="probe";return value;};
  return {push,finish};
}
