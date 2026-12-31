/** 🧱 Adds bounded unrelated records to keep a real wall proof observable. */
import assert from 'node:assert/strict';import {buildRailSiblingFixture} from './ifc4-rail-large-sibling-fixture.ts';
/** 🌿 Extends the sibling fixture without touching selected geometry. */
export async function buildRailCancelFixture(){const {before,after}=await buildRailSiblingFixture(),rows=Array.from({length:12000},(_,i)=>'#'+(50000+i)+'=IFCCARTESIANPOINT(('+i+'.,0.,0.));').join('\n')+'\n',insert=(s:string)=>{assert.equal(s.split('\n#214=').length,2);return s.replace('\n#214=','\n'+rows+'#214=');};return {before:insert(before),after:insert(after)};}
