/** 🩹️ Contract: a capture that reads a torn live tree (an import whose target a peer has not replicated yet) goes around the tear and never reads a group of files that is not import-coherent. Vectors are language-agnostic; the closure is also checked by an independent brute force over every assignment of files to their live or proven bytes.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{tornMissV1,tornStateV1,tornWalkV1}from"../🟦️.ts";
import vectors from"./vectors.json"with{type:"json"};

type Graph=Record<string,readonly string[]>;
const coherent=(entry:string,files:Readonly<Record<string,"live"|"proven">>,live:Graph,proven:Graph)=>{
 if(!(entry in files))return false;
 for(const[path,group]of Object.entries(files)){
  if(group==="live"&&!(path in live))return false;
  if(group==="proven"&&!(path in proven))return false;
  for(const next of(group==="live"?live[path]!:proven[path]!))if(!(next in files))return false;
 }
 return true;
};
const bruteForce=(entry:string,live:Graph,proven:Graph)=>{
 const paths=[...new Set([...Object.keys(live),...Object.keys(proven)])];let found=false;
 const choices:("live"|"proven"|undefined)[][]=[[]];
 for(const path of paths){const options=[undefined as undefined,...(path in live?["live"as const]:[]),...(path in proven?["proven"as const]:[])];for(const row of choices.splice(0))for(const option of options)choices.push([...row,option]);}
 for(const row of choices){const files:Record<string,"live"|"proven">={};row.forEach((group,index)=>{if(group)files[paths[index]!]=group;});if(coherent(entry,files,live,proven)){found=true;break;}}
 return found;
};

for(const vector of vectors.cases)test(vector.name,()=>{
 const result=tornWalkV1(vector.entry,vector.live as Graph,vector.proven as Graph);
 if(vector.files===null){expect(result).toBeUndefined();return;}
 expect(result?.files).toEqual(vector.files as Record<string,"live"|"proven">);
 expect(result?.holes.map(hole=>[hole.path,hole.importer,hole.reason])).toEqual(vector.holes as string[][]);
 expect(coherent(vector.entry,result!.files,vector.live as Graph,vector.proven as Graph)).toBe(true);
});

test("every closure the walk answers is import-coherent and exists for the brute force too",()=>{
 const names=["door","a","b","c"];let seed=7;const next=()=>(seed=(seed*1103515245+12345)&0x7fffffff)/0x7fffffff;
 for(let round=0;round<400;round++){
  const graph=()=>{const row:Graph={};for(const name of names)if(next()<0.75)row[name]=names.filter(target=>target!==name&&next()<0.35);return row;};
  const live=graph(),proven=graph(),result=tornWalkV1("door",live,proven);
  if(result!==undefined)expect(coherent("door",result.files,live,proven)).toBe(true);
  if(result!==undefined)expect(bruteForce("door",live,proven)).toBe(true);
 }
});

test("an importer that was already held and still misses leaves the closure instead of looping",()=>{
 const state=tornStateV1(),has=(path:string)=>path==="a"||path==="x";
 expect(tornMissV1(state,{path:"y",importer:"a"},has)).toBe("restart");
 expect([...state.forced]).toEqual(["a"]);
 expect(tornMissV1(state,{path:"y",importer:"a"},has)).toBe("restart");
 expect([...state.excluded]).toEqual(["a"]);
 expect(tornMissV1(state,{path:"y",importer:"a"},has)).toBe("refuse");
});
