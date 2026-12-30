import {readFileSync} from "node:fs";
const [mod,parser,rows]=process.argv.slice(2);
const {settleVerdictV1}=await import(mod!),{settleDefinitionsV1}=await import(parser!);
const ignoreText=readFileSync("/Users/ueli/Documents/semio/.gitignore","utf8"),count:Record<string,number>={},odd:string[]=[];
for(const r of JSON.parse(readFileSync(rows!,"utf8"))){
 const found=settleVerdictV1({path:r.path,base:readFileSync(r.base),live:readFileSync(r.live),save:readFileSync(r.save),ageMs:3_600_000,ignoreText},settleDefinitionsV1),git=readFileSync(r.gitFile),live=readFileSync(r.live);
 const judge=r.git!==0?"git conflict":git.equals(live)?"git equals live":"git clean",key=`${found.verdict}/${found.reason} | ${judge}`;
 count[key]=(count[key]??0)+1;
 const equal=found.merged===undefined?null:Buffer.from(found.merged).equals(git);
 if(r.tonight||equal===false||found.verdict==="merge"&&r.git!==0||judge==="git clean"&&found.verdict!=="merge")odd.push(`${r.tonight?"TONIGHT ":""}${found.verdict}/${found.reason} | ${judge}${equal===null?"":equal?" | same bytes as git":" | OTHER BYTES THAN GIT"} | ${r.path.slice(-72)}`);
}
console.log(JSON.stringify(count,null,1));console.log(odd.join("\n"));
