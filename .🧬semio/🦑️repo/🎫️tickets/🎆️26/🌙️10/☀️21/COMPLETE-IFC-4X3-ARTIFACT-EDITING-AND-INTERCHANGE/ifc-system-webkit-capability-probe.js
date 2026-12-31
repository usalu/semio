/** 🧰 Checks JSPI globals inside a real WebKit module Worker. */
(async()=>{
  const send=message=>window.webkit.messageHandlers.proof.postMessage(message);
  const worker=new Worker("/proof-native-capability.js",{type:"module"});
  try{
    const jspi=await new Promise((resolve,reject)=>{
      const timer=setTimeout(()=>reject(Error("module Worker timed out")),5000);
      worker.onmessage=event=>{clearTimeout(timer);resolve(event.data);};
      worker.onerror=event=>{clearTimeout(timer);reject(Error(event.message));};
    });
    send({ok:true,engine:navigator.userAgent,jspi});
  }catch(error){send({ok:false,engine:navigator.userAgent,error:String(error)});}
  finally{worker.terminate();}
})();
true;
