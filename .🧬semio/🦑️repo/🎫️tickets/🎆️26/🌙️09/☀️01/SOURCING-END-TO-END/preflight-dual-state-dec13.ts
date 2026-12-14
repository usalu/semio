import {strict as assert} from "node:assert";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),products=process.env.SEMIO_MACHINE_STATE_DIRECTORY,dependencies=process.env.SEMIO_DEPENDENCIES_STATE_DIRECTORY;
assert.equal(process.env.SEMIO_MACHINE_STATE_SCOPE,"products");assert.ok(products&&dependencies);
const base=join(root,"🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state"),ts=await import(pathToFileURL(join(base,"🟦️.ts")).href),mjs=await import(pathToFileURL(join(base,"🟨️.mjs")).href);
const cases=[["dependencies",[".cache","b","d","m"],join(dependencies,"b","d","m")],["products",[".cache","b","p","m"],join(products,"b","p","m")],["tools",[".cache","b","t","m"],join(root,".cache","b","t","m")],["rust",[".cache","b","r","m"],join(root,".cache","b","r","m")],["leases",[".cache","b","l","m"],join(root,".cache","b","l","m")]] as const;
for(const [name,parts,expected] of cases){assert.equal(ts.machineResolvedPathV1(root,parts,process.env),resolve(expected),name+" TS");assert.equal(mjs.machinePathV1(root,...parts),resolve(expected),name+" MJS");}
assert.equal(ts.machineStateIdentityKeyV1(root,process.env),JSON.stringify(["products",products,"dependencies",dependencies]));
console.log(JSON.stringify({version:1,products,dependencies,paths:Object.fromEntries(cases.map(([name,,expected])=>[name,expected]))}));
