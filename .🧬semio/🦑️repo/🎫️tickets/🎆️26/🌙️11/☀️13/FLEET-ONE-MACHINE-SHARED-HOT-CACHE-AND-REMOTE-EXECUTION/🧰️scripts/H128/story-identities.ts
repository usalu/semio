/** H128: prints the story identities the live tree has that the storybook-discovery fixture lacks, and the fixture paths the tree lacks. */
import {readFileSync} from "node:fs";
import {join,relative,resolve,sep} from "node:path";
import fg from "fast-glob";
import {loadCsf} from "storybook/internal/csf-tools";
import {buildScopeStoryGlobs,resolveActiveScopes} from "/Users/ueli/Documents/semio/.storybook/📖️stories/🧭️coordination/🟦️.ts";
const root="/Users/ueli/Documents/semio",fixture=JSON.parse(readFileSync(process.argv[2]!,"utf8")) as {stories:{path:string}[]};
const storybook=join(root,".storybook"),matches=await fg(buildScopeStoryGlobs(resolveActiveScopes("")),{cwd:storybook,onlyFiles:true,unique:true});
const actual=matches.map(p=>relative(root,resolve(storybook,p)).split(sep).join("/")).sort(),have=new Set(fixture.stories.map(s=>s.path));
const rows=actual.filter(p=>!have.has(p)).map(path=>{const parsed=loadCsf(readFileSync(join(root,path),"utf8"),{fileName:path,makeTitle:t=>t}).parse();return{path,title:parsed.meta?.title,stories:Object.entries(parsed._stories).map(([exportName,story])=>({exportName,id:story.id,name:story.name}))};});
console.log(JSON.stringify({missingInFixture:rows,missingOnDisk:[...have].filter(p=>!actual.includes(p))},null,2));
