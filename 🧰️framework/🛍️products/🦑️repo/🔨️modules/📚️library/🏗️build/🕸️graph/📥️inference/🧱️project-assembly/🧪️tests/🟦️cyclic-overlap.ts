/** 🔁️ Law: a generator contract target hashes only its declared inputs, so no broad source group of its crates (which hold the importers of the producer's compile output) turns the producer of those outputs into a dependency of the generator and closes a task cycle with the producer's own dependency on the generator. */
import{expect,test}from"bun:test";
import{readFileSync}from"node:fs";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{generatorContractTargetNamesV1,generatorTargetInputsV1,nativeTargetInputsV1}from"../🟨️.mjs";

type Fixture={project:string;root:string;contracts:Record<string,any>;generated:string[];declared:string[];broadGroups:string[];expectedGeneratorTargets:string[];expectedInputs:string[];cycle:{producer:string;groupsReachingProducerOutput:string[]}};
const fixture:Fixture=JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)),"🔣️cyclic-overlap.json"),"utf8"));
const edges=(inputs:readonly unknown[])=>inputs.filter(input=>typeof input==="string"&&fixture.cycle.groupsReachingProducerOutput.includes(input)).length>0?[["generator",fixture.cycle.producer]]:[];
const hasCycle=(inputs:readonly unknown[])=>{const graph=new Map<string,string[]>([[fixture.cycle.producer,["generator"]],["generator",edges(inputs).map(edge=>edge[1]!)]]);const visit=(node:string,path:Set<string>):boolean=>{if(path.has(node))return true;path.add(node);const hit=(graph.get(node)??[]).some(next=>visit(next,path));path.delete(node);return hit;};return visit("generator",new Set());};

test("the generator targets of a project are exactly the generate, preview and check targets its own owned contracts name",()=>{
  expect([...generatorContractTargetNamesV1(fixture.contracts,fixture.root,fixture.project)].sort()).toEqual(fixture.expectedGeneratorTargets);
});

test("a generator target keeps only its generated and authored inputs and no broad source group",()=>{
  const inputs=generatorTargetInputsV1(fixture.generated,fixture.declared);
  expect(inputs).toEqual(fixture.expectedInputs);
  for(const group of fixture.broadGroups)expect(inputs).not.toContain(group);
});

test("the broad native groups close the cycle through the producer of a compile output and the generator rule does not",()=>{
  expect(hasCycle(nativeTargetInputsV1(true,fixture.generated,fixture.declared))).toBe(true);
  expect(hasCycle(nativeTargetInputsV1(false,fixture.generated,fixture.declared))).toBe(true);
  expect(hasCycle(generatorTargetInputsV1(fixture.generated,fixture.declared))).toBe(false);
});
