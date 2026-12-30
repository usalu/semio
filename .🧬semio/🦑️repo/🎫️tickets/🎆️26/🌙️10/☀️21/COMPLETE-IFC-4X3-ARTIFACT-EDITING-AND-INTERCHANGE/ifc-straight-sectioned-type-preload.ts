/** 🔬 Resolves a virtual mapped sectioned solid alongside its occurrence evaluator. */
import "./ifc-straight-sectioned-solid-preload.ts";
import {plugin} from "bun";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {sectionedTypeSource,typePreview} from "./ifc-straight-sectioned-type-overlay.ts";
const contents=sectionedTypeSource(readFileSync(typePreview,"utf8"));
plugin({name:"ifc-straight-sectioned-type",setup(builder){
  builder.onLoad({filter:/type-preview[.]ts$/u},({path})=>{
    if(resolve(path)===typePreview)return {contents,loader:"ts",resolveDir:dirname(path)};
  });
}});
