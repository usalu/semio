import * as persist from "../../🟨️.mjs";
self.onmessage=(event:MessageEvent<string>)=>{
 const root=event.data;
 for(let revision=1;revision<=100;revision++)persist.storeHalfV1({root,format:"f",registryDigest:"r",owner:"o",half:"inputs",question:"q",facts:{revision,text:"owner".repeat(8000)},rows:[]});
 self.postMessage("done");
};
