/** 🧪 Exercises native occurrence-bound normal evidence with an independent Three.js oracle. */
import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Vector3,Triangle} from "three";
import {proveNormalFrameSteps,normalFrameCurrentSteps} from "./ifc-native-normal.ts";
import cases from "./ifc-native-normal-cases.json";
import schema from "./ifc-native-normal.schema.json";
const drain=<T>(g:Generator<void,T,void>)=>{for(;;){const r=g.next();if(r.done)return r.value}};
test("bounded normal orientation refuses opposition and ill-conditioned data",()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const p:[[number,number,number],[number,number,number],[number,number,number]]=[[0,0,0],[1,0,0],[0,1,0]];
 const n=new Triangle(...p.map(v=>new Vector3(...v)) as [Vector3,Vector3,Vector3]).getNormal(new Vector3());
 for(const {name,expected} of cases.cases){
  const normal:[number,number,number]=name==="aligned"?[0,0,1]:name==="opposite"?[0,0,-1]:[1,0,0];
  const positions=name==="degenerate"?[[0,0,0],[0,0,0],[0,1,0]] as typeof p:p;
  const mesh={positions,indices:[0,1,2],normals:[normal],normalIndices:[0,0,0]};
  expect(!!drain(proveNormalFrameSteps(mesh))).toBe(expected);
  if(name==="aligned"||name==="opposite")expect(n.dot(new Vector3(...normal))>0).toBe(expected);
 }
});

test("snapshot is immutable, currentness fails on aliases and bounded work is cooperative",()=>{
 const mesh={positions:[[0,0,0],[1,0,0],[0,1,0]],indices:[0,1,2],normals:[[0,0,1]],normalIndices:[0,0,0]};
 const work=proveNormalFrameSteps(mesh);expect(work.next().done).toBe(false);const proof=drain(work)!;expect(proof).toBeDefined();expect(Object.isFrozen(proof.positions[0])).toBe(true);
 expect(drain(normalFrameCurrentSteps(mesh,proof))).toBe(true);mesh.positions[0]![0]=5;expect(drain(normalFrameCurrentSteps(mesh,proof))).toBe(false);expect(proof.positions[0]).toEqual([0,0,0]);mesh.positions[0]![0]=0;
 mesh.normalIndices[1]=7;expect(drain(normalFrameCurrentSteps(mesh,proof))).toBe(false);
 const oversized={...mesh,indices:Array(3075).fill(0),normalIndices:Array(3075).fill(0)};expect(drain(proveNormalFrameSteps(oversized))).toBeUndefined();
 expect(drain(proveNormalFrameSteps({...mesh,indices:[0,1,2],normalIndices:[0,0,0],normals:[[0,0,Number.NaN]]}))).toBeUndefined();
});
