/** 🧪 Bundle-size probe only; not a production worker. */
import {readIfc4x3StepWorkerPreview} from "ifc-geometry-probe";
self.onmessage=async({data})=>{
 if(data.kind==="detect-ready"){self.postMessage({kind:"detect-ready"});return}
 if(data.kind==="ifc4x3-preview"){try{self.postMessage({kind:"ifc4x3-preview",...await readIfc4x3StepWorkerPreview(data.source)})}catch(error){self.postMessage({kind:"ifc4x3-error",message:String(error)})}}
};
