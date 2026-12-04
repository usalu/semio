function createSender(stream,invocation,maximumBytes,drainMilliseconds){
 let pending=0,lost=false,closing=false,wake=()=>{};
 stream.on("error",()=>{lost=true;wake();});
 function write(row){
  const bytes=Buffer.from(JSON.stringify({invocation,...row})+"\n");
  if(stream.destroyed||pending+bytes.length>maximumBytes){lost=true;return false;}
  pending+=bytes.length;
  try{stream.write(bytes,error=>{pending-=bytes.length;if(error)lost=true;wake();});return true;}catch{pending-=bytes.length;lost=true;wake();return false;}
 }
 function emit(event){if(closing){lost=true;return false;}return write(event);}
 async function finish(){
  closing=true;let expired=false;
  const timer=setTimeout(()=>{expired=true;lost=true;wake();},drainMilliseconds);
  const drain=async()=>{while(pending&&!expired&&!stream.destroyed)await new Promise(resolve=>{wake=resolve;});};
  try{
   await drain();
   if(!expired&&!stream.destroyed){write({kind:"complete",loss:lost});await drain();}
   if(expired||stream.destroyed){stream.destroy();return false;}
   stream.end();return !lost;
  }finally{clearTimeout(timer);wake=()=>{};}
 }
 return {emit,finish};
}
module.exports={createSender};
