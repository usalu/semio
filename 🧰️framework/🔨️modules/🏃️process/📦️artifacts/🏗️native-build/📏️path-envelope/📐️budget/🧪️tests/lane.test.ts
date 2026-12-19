/** 📏️ Worst-case compiler lane path computed from the path-envelope, cache budget, sibling, darwin substrate and short-base schemas alone: no checkout, no git.
 * @see ../../🧬️schema/🔣️.json */
import {test,expect} from "bun:test";
import {cargoCompilerIntermediatePathsV1} from "../../🟦️.ts";
import {canonicalLanesV1,canonicalRootsV1,cargoBudgetV1,laneDirectoryV1,worstCaseRootV1} from "../🟦️.ts";
import {checkoutShortParentV1} from "../../../../../🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts";
import shortBaseSchema from "../../../../../🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json" with { type: "json" };
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };
import siblingSchema from "../../../💾️storage/📍️sibling/🧬️schema/🔣️.json" with { type: "json" };
import cachePolicy from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with { type: "json" };
import substrateSchema from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🧬️schema/🔣️.json" with { type: "json" };
const shortBase=shortBaseSchema.definitions.Protocol.const.shortBase;
const budget=schema.definitions.Budget.const,policy=schema.definitions.Policy.const,partitions=cachePolicy.partitions,sibling=siblingSchema.definitions.Protocol.const,substrate=substrateSchema.definitions.Protocol.const;

test("the darwin compiler lane layout is the declared partition, funded child key and mount of its schemas, below the short root of the checkout",()=>{
 const darwin=budget.roots.find(row=>row.id==="macos")!,parent=partitions.darwinCompilerParent.directory;
 expect(partitions.darwinCompilerParent.placement).toBe("short-root");
 expect(darwin.cacheDirectory).toBe(parent+"-{sibling}/m/u");
 expect(budget.shortRootHashCharacters).toBe(shortBase.hashCharacters);
 expect(darwin.laneRoot).toBe("/Users/{account}/"+shortBase.homeDirectory+"/{hash}");
 expect(budget.siblingCharacters).toBe(substrate.childKeyCharacters);
 expect(budget.siblingCharacters).toBeGreaterThanOrEqual(sibling.hashMinimumCharacters);expect(budget.siblingCharacters).toBeLessThanOrEqual(sibling.hashMaximumCharacters);
 expect(darwin.cacheDirectory.endsWith("/"+sibling.mountDirectory+"/u")).toBe(true);
});
test("the darwin compiler fence is a private directory of its own below the short root that no other partition shares",()=>{
 const parent=partitions.darwinCompilerParent.directory,fence=parent.slice(0,parent.lastIndexOf("/"));
 expect(fence).toBe("x");
 expect(fence.split("/").length).toBe(1);
 for(const [id,partition] of Object.entries(partitions))if(id!=="darwinCompilerParent"){
  expect([id,(partition as {placement?:string}).placement]).toEqual([id,undefined]);
  expect([id,partition.directory===fence||partition.directory.startsWith(fence+"/")]).toEqual([id,false]);
 }
});
test("the short root has a fixed length whatever the checkout root, derived by the one placement of the cut store and the snapshot lanes",()=>{
 const darwin=canonicalRootsV1().find(row=>row.id==="macos")!,home="/Users/"+"a".repeat(budget.accountCharacters);
 for(const checkout of [darwin.root,"/Users/a/Documents/semio","/Users/"+"a".repeat(budget.accountCharacters)+"/Documents/"+"d".repeat(120)]){
  const derived=checkoutShortParentV1(checkout,{},home,()=>undefined);
  expect([checkout.length,derived.length]).toEqual([checkout.length,darwin.laneRoot.length]);
  expect(derived.startsWith(home+"/"+shortBase.homeDirectory+"/")).toBe(true);
 }
});
test("the longest compiler path below the root-length allowance of every platform fits the 256 character bound",()=>{
 const widest=Math.max(...canonicalRootsV1().filter(row=>!row.shortRoot).map(row=>row.root.length));
 expect(budget.rootAllowanceCharacters).toBeGreaterThanOrEqual(widest);
 for(const canonical of canonicalLanesV1()){
  const root=worstCaseRootV1(canonical),directory=laneDirectoryV1(root),flavor=root.flavor,separator=flavor==="win32"?"\\":"/";
  const closed=root.laneRoot.length+1+root.cacheDirectory.length+1+budget.laneDirectory.length+1+budget.laneCharacters+1+policy.temporaryDirectory.length+1+policy.temporaryAttemptCharacters+1+policy.temporaryFileCharacters;
  const longest=Math.max(...cargoCompilerIntermediatePathsV1(directory,[{packageName:"p".repeat(200),name:"n".repeat(200),platform:null,profileName:"prototype",kind:"library",operation:"build"}],flavor).filter(path=>path.startsWith(directory+separator+policy.temporaryDirectory+separator)).map(path=>path.length));
  expect([canonical.id,root.laneRoot.length]).toEqual([canonical.id,canonical.shortRoot?canonical.laneRoot.length:budget.rootAllowanceCharacters]);
  expect([canonical.id,longest]).toEqual([canonical.id,closed]);
  expect(longest,canonical.id).toBeLessThanOrEqual(policy.maximumCharacters);
 }
});

test("the native fallback lane inside the checkout is a lane of its own with the same bound as the funded lane below the short root",()=>{
 expect(canonicalLanesV1().map(row=>[row.id,row.shortRoot])).toEqual([["macos",true],["macos-fallback",false],["linux",false],["windows",false]]);
 const fallback=canonicalLanesV1().find(row=>row.id==="macos-fallback")!;
 expect(laneDirectoryV1(fallback)).toBe("/"+"a".repeat(budget.roots[0]!.fallbackRootCharacters!-1)+"/.cache/b/r/m/u/l/q000000");
 const rows=cargoBudgetV1([{name:"p".repeat(60),lib:"p".repeat(60),others:[],zones:[]}]).table.filter(row=>row.target==="host");
 expect(rows.map(row=>row.root)).toEqual(["macos","macos","macos-fallback","macos-fallback","linux","linux","windows","windows"]);
 for(const row of rows)expect(row.length,row.root).toBeLessThanOrEqual(policy.maximumCharacters);
});
