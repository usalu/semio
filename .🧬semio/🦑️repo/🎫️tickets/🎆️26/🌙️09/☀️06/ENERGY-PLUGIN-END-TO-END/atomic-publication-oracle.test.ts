import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {Plane,Vector3} from "three";
import geometry from "./atomic-geometry-fixture.json" with {type:"json"};
import payloadSchema from "./atomic-geometry.schema.json" with {type:"json"};
import law from "./atomic-publication.fixture.json" with {type:"json"};
import lawSchema from "./atomic-publication.schema.json" with {type:"json"};

type Kind="surface"|"aperture";
const ring=(kind:Kind,y:number)=>geometry.before[kind].map(([x,,z])=>[x,y,z]);
const beforeY=law.beforeY,afterY=beforeY+law.deltaY;
const before={surface:ring("surface",beforeY),aperture:ring("aperture",beforeY)},after={surface:ring("surface",afterY),aperture:ring("aperture",afterY)};
const vector=(v:number[])=>new Vector3(v[0],v[1],v[2]);
const coplanar=(host:number[][],window:number[][])=>{const plane=new Plane().setFromCoplanarPoints(vector(host[0]!),vector(host[1]!),vector(host[2]!));return window.every(p=>Math.abs(plane.distanceToPoint(vector(p)))<1e-12);};
const payload=(state:typeof before)=>({surfaces:[{id:geometry.surfaceId,verticesM:state.surface}],apertures:[{id:geometry.apertureId,verticesM:state.aperture}]});
const rows=(db:Database)=>db.query<{kind:Kind;vertices:string},[]>("SELECT kind,vertices FROM visible ORDER BY kind").all();
const snapshot=(db:Database)=>Object.fromEntries(rows(db).map(row=>[row.kind,JSON.parse(row.vertices)]));
const setup=()=>{const db=new Database(":memory:");db.run("CREATE TABLE visible(kind TEXT PRIMARY KEY,vertices TEXT NOT NULL)");db.run("CREATE TABLE staged(kind TEXT PRIMARY KEY,vertices TEXT NOT NULL)");for(const kind of law.stages as Kind[])db.run("INSERT INTO visible VALUES(?,?)",kind,JSON.stringify(before[kind]));return db;};
const stage=(db:Database,kind:Kind)=>db.run("INSERT INTO staged VALUES(?,?)",kind,JSON.stringify(after[kind]));

test("private prefixes never publish mixed geometry and cancel without mutation",()=>{
 const ajv=new Ajv();expect(ajv.validate(lawSchema,law)).toBe(true);expect(ajv.validate(payloadSchema,payload(before))).toBe(true);expect(ajv.validate(payloadSchema,payload(after))).toBe(true);
 expect(coplanar(before.surface,before.aperture)).toBe(true);expect(coplanar(after.surface,after.aperture)).toBe(true);expect(coplanar(after.surface,before.aperture)).toBe(false);expect(coplanar(before.surface,after.aperture)).toBe(false);
 for(const cut of law.cancelAfter){const db=setup();try{const initial=rows(db);for(const kind of (law.stages as Kind[]).slice(0,cut)){stage(db,kind);expect(rows(db)).toEqual(initial);}db.run("DELETE FROM staged");expect(rows(db)).toEqual(initial);expect(snapshot(db)).toEqual(before);}finally{db.close();}}
});

test("one private publication retains exact inverse even when reverse arithmetic drifts",()=>{
 const db=setup();try{const initial=rows(db);for(const kind of law.stages as Kind[]){stage(db,kind);expect(rows(db)).toEqual(initial);}expect(afterY-law.deltaY).not.toBe(beforeY);
  db.run("CREATE TABLE undo(kind TEXT PRIMARY KEY,vertices TEXT NOT NULL)");db.run("INSERT INTO undo SELECT * FROM visible");db.run("BEGIN");db.run("UPDATE visible SET vertices=(SELECT vertices FROM staged WHERE staged.kind=visible.kind)");db.run("COMMIT");expect(snapshot(db)).toEqual(after);expect(coplanar(snapshot(db).surface,snapshot(db).aperture)).toBe(true);
  db.run("BEGIN");db.run("UPDATE visible SET vertices=(SELECT vertices FROM undo WHERE undo.kind=visible.kind)");db.run("COMMIT");expect(rows(db)).toEqual(initial);expect(snapshot(db)).toEqual(before);
 }finally{db.close();}
});
