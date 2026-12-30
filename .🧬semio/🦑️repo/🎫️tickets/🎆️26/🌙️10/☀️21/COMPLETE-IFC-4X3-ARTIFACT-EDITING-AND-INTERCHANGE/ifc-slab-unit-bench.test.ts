import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {inspectIfc4x3SlabOpening} from "./ifc-slab-opening.ts";
const root=`${process.cwd()}/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any`;
const {parseIfc4x3Step}=await import(`${root}/🚪️io/step.ts`);
test("measure unit-phase checkpoints on 5000 unrelated rows",async()=>{const snapshot=await parseIfc4x3Step(await readFile(`${root}/🧪️fixtures/official/slab-openings.ifc`,"utf8"));for(let i=0;i<5000;i++)snapshot.entities.push({id:BigInt(10000+i),name:"IFCMATERIAL",args:[]});const elapsed:number[]=[],checkpoints:number[]=[];for(let i=0;i<4;i++){let count=0;const start=performance.now();await inspectIfc4x3SlabOpening(snapshot,{openingId:325n},{progress:event=>{if(event.phase==="slab-opening-units")count++;}});if(i){elapsed.push(performance.now()-start);checkpoints.push(count);}}expect(checkpoints.every(n=>n>0)).toBe(true);console.log(JSON.stringify({unrelatedRows:5000,unitPhaseProgressEvents:checkpoints,totalInspectionMs:elapsed.map(x=>+x.toFixed(2))}));});
