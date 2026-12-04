function createReceiver(invocation,maximumEvents,maximumLine){
 let pending="",lost=false,complete=false;const events=[];
 function line(raw){
  if(complete||raw.length>maximumLine){lost=true;return;}
  let row;try{row=JSON.parse(raw);}catch{lost=true;return;}
  if(!row||row.invocation!==invocation){lost=true;return;}
  if(row.kind==="complete"){complete=true;if(row.loss!==false)lost=true;return;}
  if(!["start","end"].includes(row.kind)||typeof row.task!=="string"||!row.task||row.kind==="end"&&typeof row.status!=="string"){lost=true;return;}
  if(events.length>=maximumEvents){lost=true;return;}
  events.push(row);
 }
 return {push(chunk){
  if(lost&&pending.length>maximumLine)return;
  pending+=chunk;
  let end;while((end=pending.indexOf("\n"))>=0){line(pending.slice(0,end));pending=pending.slice(end+1);}
  if(pending.length>maximumLine){lost=true;pending="";complete=true;}
 },finish(){if(pending||!complete)lost=true;},result(){return {events:[...events],loss:lost};}};
}
module.exports={createReceiver};
