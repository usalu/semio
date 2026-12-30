/** 🔬 Resolves only the proposed sectioned solid source inside its virtual native location. */
import {plugin} from "bun";
import {dirname,resolve} from "node:path";
import {updates} from "./ifc-straight-sectioned-solid-overlay.ts";
const sources=updates();
plugin({
  name:"ifc-straight-sectioned-solid",
  setup(builder){
    builder.onResolve({filter:/sectioned-solid[.]ts$/u},({path,importer})=>{
      const target=resolve(dirname(importer),path);
      if(sources.has(target))return {path:target};
    });
    builder.onLoad({filter:/(?:geometry|sectioned-solid)[.]ts$/u},({path})=>{
      const contents=sources.get(resolve(path));
      if(contents!==undefined)return {contents,loader:"ts",resolveDir:dirname(path)};
    });
  },
});
