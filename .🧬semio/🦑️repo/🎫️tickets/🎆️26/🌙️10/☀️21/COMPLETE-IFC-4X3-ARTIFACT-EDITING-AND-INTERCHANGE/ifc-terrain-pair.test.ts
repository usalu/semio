/** 🧪 True one-shared-vertex crossing and tangency still refuse. */
import {expect,test} from 'bun:test';import './ifc-terrain-pair-test-preload.ts';import {file} from './ifc-terrain-separation-overlay.ts';import {resolve} from 'node:path';import {root} from './ifc-straight-sectioned-solid-fixture.ts';
const {testOnlyIntersections}=await import(file),{runIfcIoSteps}=await import(resolve(root,'🚪️io/control.ts'));
const check=(other:number[][])=>runIfcIoSteps(testOnlyIntersections({vertices:[[0,0,0],[1,0,0],[0,1,0],...other],triangles:[[0,1,2],[0,3,4]]}),{batchSize:1},'pair');
test('strictly separated shared vertex is safe',async()=>{await expect(check([[.2,.2,1e-8],[.3,.4,2e-8]])).resolves.toBeUndefined();});
test('real transverse crossing remains refused',async()=>{await expect(check([[.2,.2,1e-8],[.4,.4,-1e-8]])).rejects.toThrow('self-intersecting-solid');});
test('contact along a nonshared edge remains refused',async()=>{await expect(check([[.2,.2,0],[.4,.4,1e-8]])).rejects.toThrow('self-intersecting-solid');});
test('coplanar area overlap remains refused',async()=>{await expect(check([[.2,.2,0],[.4,.2,0]])).rejects.toThrow('self-intersecting-solid');});
