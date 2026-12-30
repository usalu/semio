/** 🧪 Exact IEEE-754 plane signs do not ignore crossing or coplanar contact. */
import {expect,test} from 'bun:test';import Ajv from 'ajv/dist/2020';import schema from './ifc-terrain-shared-vertex.schema.json';import vectors from './ifc-terrain-shared-vertex-cases.json';import {exactSharedVertexSeparation} from './ifc-terrain-shared-vertex.ts';
test('neutral vectors satisfy their closed schema',()=>expect(new Ajv({strict:true}).validate(schema,vectors)).toBe(true));
test('closed neutral shared-vertex vectors',()=>{for(const row of vectors.cases)expect(exactSharedVertexSeparation(row.triangle,row.other)).toBe(row.separated);});
test('non-finite coordinates never acquire separation',()=>{expect(exactSharedVertexSeparation([[NaN,0,0],[1,0,0],[0,1,0]],[[0,0,1],[0,0,2]])).toBe(false);});

test('finite binary64 exponent extremes are exact and bounded',()=>{const a=[[0,0,0],[1,0,0],[0,1,0]],tiny=Number.MIN_VALUE;expect(exactSharedVertexSeparation(a,[[.2,.3,tiny],[.3,.4,2*tiny]])).toBe(true);expect(exactSharedVertexSeparation(a,[[.2,.3,tiny],[.3,.4,-tiny]])).toBe(false);expect(exactSharedVertexSeparation([[Number.MAX_VALUE,0,0],[0,Number.MIN_VALUE,0],[0,0,1]],[[0,0,0],[1,1,1]])).toBe(false);});
