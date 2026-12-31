/** 🧪 Checks source-owned side-boundary lines without creating a solid. */
import {expect,test} from 'bun:test';
import {Vector3} from 'three';
import {parseIfc4x3Step} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts';
import {extractIfc4x3Triangles} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts';
import {inspectLowerWirePreview} from './ifc-lower-wire-preview.ts';
const file='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc';
test('four native side segments remain separate from unsupported solid',async()=>{
 const source=await Bun.file(file).text(),snapshot=await parseIfc4x3Step(source),original=await extractIfc4x3Triangles(snapshot),signal=new AbortController().signal;
 expect(original.artifact).toHaveLength(0);const retained=original.diagnostics.find(d=>d.code==='geometry.unsupported-item'&&d.entityIds.includes(180n));expect(retained).toBeDefined();
 const result=await inspectLowerWirePreview(source,181n,original.diagnostics,{signal,checkCurrent:()=>{}});
 expect(result.diagnostics).toBe(original.diagnostics);expect(result.lines).toHaveLength(4);expect(result.segments.map(s=>[s.edgeId,s.surfaceId,s.faceId,s.startVertexId,s.endVertexId])).toEqual([[49n,122n,131n,30n,36n],[61n,170n,179n,36n,34n],[57n,154n,163n,34n,32n],[53n,138n,147n,32n,30n]]);
 expect(result.lines).toEqual([[[-.5,-.5,0],[-.5,.5,0]],[[-.5,.5,0],[.5,.5,0]],[[.5,.5,0],[.5,-.5,0]],[[.5,-.5,0],[-.5,-.5,0]]]);
 for(const line of result.lines)expect(new Vector3(...line[0]).distanceTo(new Vector3(...line[1]))).toBe(1);
 expect(result.status).toBe('side-boundaries-only');expect(result.notice.en).toContain('not a validated trim');expect(result.notice.de).toContain('nicht');
 await expect(inspectLowerWirePreview(source,182n,original.diagnostics,{signal,checkCurrent:()=>{}})).rejects.toThrow('wire.owner');
 await expect(inspectLowerWirePreview(source,181n,[],{signal,checkCurrent:()=>{}})).rejects.toThrow('wire.diagnostic');
 await expect(inspectLowerWirePreview(source.replace('0.00001','0.00002'),181n,original.diagnostics,{signal,checkCurrent:()=>{}})).rejects.toThrow('lower.source-digest');
 const abort=new AbortController();await expect(inspectLowerWirePreview(source,181n,original.diagnostics,{signal:abort.signal,checkCurrent:()=>{},progress:()=>abort.abort()})).rejects.toThrow();
 let current=true;await expect(inspectLowerWirePreview(source,181n,original.diagnostics,{signal,checkCurrent:()=>{if(!current)throw Error('stale')},progress:()=>{current=false}})).rejects.toThrow('stale');
});
