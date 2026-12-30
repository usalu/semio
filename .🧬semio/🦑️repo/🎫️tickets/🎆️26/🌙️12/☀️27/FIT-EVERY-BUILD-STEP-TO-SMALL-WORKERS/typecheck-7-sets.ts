/** 📐️ Writes, for each named file, the configuration the type check writes for it (the command's own writer and the native module's defaults), in the project the command picks, into the given folder; says project, type packages and the walk's count. Usage: bun typecheck-7-sets.ts <out> <label>=<file>[,<file>...][@<project id>]... (run from the repository root). */
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";

const root=process.cwd(),out=process.argv[2]!,library=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck");
const check=await import(join(library,"🟦️.ts")),native=await import(join(library,"🔷️native-program/🟦️.ts"));
for(const row of process.argv.slice(3)){
 const [label,rest]=row.split("=") as [string,string],[listed,asked]=rest.split("@") as [string,string?],files=listed.split(","),limits=check.readTypecheckPolicyV1(),project=asked===undefined?check.typecheckProjectOfV1(files[0]!):[...limits.projects,limits.fallback].find(row=>row.id===asked)!,folder=join(out,label),path=join(folder,project.id+".tsconfig.json");
 mkdirSync(folder,{recursive:true});
 writeFileSync(path,check.typecheckConfigurationV1(root,project,files,folder));
 const written=native.typecheckNativeConfigurationsV1(path)[0]!;
 writeFileSync(join(folder,"native.json"),written);
 console.log(label,"project",project.id,"types",JSON.parse(written).compilerOptions.types?.length??"from the chain","walk",native.typecheckNativeLoadedV1(path,root)??"outside the table");
}
