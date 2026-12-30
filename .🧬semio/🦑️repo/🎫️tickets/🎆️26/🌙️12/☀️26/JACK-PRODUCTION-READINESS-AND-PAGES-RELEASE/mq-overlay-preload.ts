import assert from "node:assert/strict";
import {existsSync} from "node:fs";
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {plugin} from "bun";

const root=process.cwd();
const tree=join(import.meta.dirname,"🗑️generated","mq","tree");
const owner="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run";
const red=process.env.MQ_MODE==="red";
assert(red||process.env.MQ_MODE==="green");
const repoPath=(base:string,path:string)=>{const suffix=relative(base,path);return suffix&&!isAbsolute(suffix)&&!suffix.startsWith(".."+sep)&&suffix!==".."?suffix:null;};

plugin({name:"Stage overlay regression source map",setup(builder){
  builder.onResolve({filter:/^(?:\.{1,2}[\\/]|\/|[A-Za-z]:[\\/])/u},({path,importer})=>{
    if(!importer)return;
    const target=isAbsolute(path)?path:resolve(dirname(importer),path);
    const staged=repoPath(tree,target), suffix=staged??repoPath(root,target);
    if(!suffix)return;
    if(suffix===join(owner,"🟦️.ts")&&red)return {path:join(root,suffix)};
    const replacement=join(tree,suffix);
    if(existsSync(replacement)&&Bun.file(replacement).size&&replacement!==target)return {path:replacement};
    if(staged&&!existsSync(target)&&existsSync(join(root,suffix)))return {path:join(root,suffix)};
  });
}});
