/** 🧪 Parses a bounded source in an isolated worker after verifying the pinned oracle files. */
import {assertWebIfcIntegrityV1} from "./native-source-webifc-integrity";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {join} from "node:path";
import lock from "./ifc-webifc-oracle-lock.json";

self.onmessage=async event=>{
  const {bytes,expected}=event.data;
  try {
    const root=join(import.meta.dirname,"🗑️generated","web-ifc-proof");
    for(const name of Object.keys(lock.files)) assertWebIfcIntegrityV1(name,await readFile(join(root,name)));
    const web=createRequire(join(root,"package.json"))(join(root,"web-ifc-api-node.js"));
    const api=new web.IfcAPI(); await api.Init();
    try {
      const model=api.OpenModel(bytes);
      if(model<0) throw Error("oracle.open");
      try {
        const ids=api.GetAllLines(model); let selected:any=null,matches=0;
        for(let i=0;i<ids.size();i++){
          const line=api.GetLine(model,ids.get(i));
          if(line?.GlobalId?.value===expected.globalId){selected=line;matches++;}
        }
        self.postMessage({schema:api.GetModelSchema(model),expressId:selected?.expressID??0,globalId:selected?.GlobalId?.value??"",type:selected?.type===web.IFCWALL?"IFCWALL":"OTHER",matches});
      } finally {api.CloseModel(model);}
    } finally {api.Dispose();}
  } catch(error) {self.postMessage({error:error instanceof Error?error.message:"oracle.failed"});}
};
