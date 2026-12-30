import { existsSync } from "node:fs";
import { dirname,isAbsolute,join,relative,resolve,sep } from "node:path";
import { plugin } from "bun";

const root=process.cwd();
const tree=join(import.meta.dirname,"🗑️generated","nf","tree");
const under=(base:string,path:string)=>{const suffix=relative(base,path);return suffix&&!isAbsolute(suffix)&&suffix!==".."&&!suffix.startsWith(".."+sep)?suffix:null;};

plugin({name:"Replay coverage stage source map",setup(builder){
  builder.onResolve({filter:/^(?:\.{1,2}[\\/]|\/|[A-Za-z]:[\\/])/u},({path,importer})=>{
    if(!importer)return;
    const target=isAbsolute(path)?path:resolve(dirname(importer),path);
    const staged=under(tree,target), suffix=staged??under(root,target);
    if(!suffix)return;
    const replacement=join(tree,suffix);
    if(existsSync(replacement)&&Bun.file(replacement).size&&replacement!==target)return {path:replacement};
    if(staged&&!existsSync(target)&&existsSync(join(root,suffix)))return {path:join(root,suffix)};
  });
}});
