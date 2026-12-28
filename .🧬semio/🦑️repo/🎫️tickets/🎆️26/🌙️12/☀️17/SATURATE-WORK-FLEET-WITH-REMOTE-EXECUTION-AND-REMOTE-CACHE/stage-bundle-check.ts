/** 📦️ Bundles every non-test TypeScript file of a stage that live already has (new ones come in through their importers) with live's tree around it, writing nothing. Usage: stage-bundle-check.ts <stage> */
import {existsSync,readFileSync} from "node:fs";import {dirname,join,relative,resolve} from "node:path";import {Glob} from "bun";import {homedir} from "node:os";
const root="/Users/ueli/Documents/semio",tree=join(homedir(),".local/share/semio",process.argv[2]!,"tree"),over=(path:string)=>{const file=join(tree,relative(root,path));return existsSync(file)?file:undefined;};
const files=[...new Glob("**/*.ts").scanSync({cwd:tree,dot:true})].filter(file=>!file.includes("🧪️tests")&&!file.includes(".test.")&&existsSync(join(root,file)));let bad=0;
for(const file of files){
 const result=await Bun.build({entrypoints:[join(root,file)],target:"bun",packages:"external",throw:false,plugins:[{name:"stage",setup(b){
  b.onResolve({filter:/^\.|^\//},a=>{const path=a.path.startsWith("/")?a.path:resolve(dirname(a.importer),a.path);return over(path)?{path}:undefined;});
  b.onLoad({filter:/\.(tsx?|json|mjs)$/},a=>{const path=over(a.path);return path?{contents:readFileSync(path,"utf8"),loader:a.path.endsWith(".json")?"json":a.path.endsWith(".mjs")?"js":a.path.endsWith("x")?"tsx":"ts"}:undefined;});
 }}]});
 if(!result.success){bad++;console.log("FAILS",file.slice(-80),result.logs.slice(0,3).map(row=>String(row).slice(0,240)).join("\n   "));}
}
console.log(files.length,"files,",bad,"fail");process.exit(bad?1:0);
