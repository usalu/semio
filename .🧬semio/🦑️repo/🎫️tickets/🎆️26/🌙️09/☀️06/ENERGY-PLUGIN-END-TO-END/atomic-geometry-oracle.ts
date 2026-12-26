/** 📐️ Independently checks the compound geometry fixture with Three.js planes. */
import {readFileSync} from "node:fs";
import {Plane, Vector3} from "three";
import Ajv from "ajv";
const law = JSON.parse(readFileSync(new URL("./atomic-geometry-fixture.json", import.meta.url), "utf8"));
const schema = JSON.parse(readFileSync(new URL("./atomic-geometry.schema.json", import.meta.url), "utf8"));
const validate = new Ajv().compile(schema);
const payload = (geometry: typeof law.before) => ({surfaces: [{id: law.surfaceId, verticesM: geometry.surface}], apertures: [{id: law.apertureId, verticesM: geometry.aperture}]});
if (!validate(payload(law.after)) || !validate(payload(law.restored)) || validate({surfaces: [], apertures: []})) throw new Error("compound payload schema failed");
const vector = (point: number[]) => new Vector3(...point as [number, number, number]);
const plane = (ring: number[][]) => new Plane().setFromCoplanarPoints(vector(ring[0]!), vector(ring[1]!), vector(ring[2]!));
const liesOn = (surface: number[][], aperture: number[][]) => aperture.every(point => Math.abs(plane(surface).distanceToPoint(vector(point))) < 1e-10);
if (!liesOn(law.before.surface, law.before.aperture) || !liesOn(law.after.surface, law.after.aperture)) throw new Error("fixture geometry is not coplanar");
if (liesOn(law.after.surface, law.before.aperture) || liesOn(law.before.surface, law.after.aperture)) throw new Error("an intermediate geometry unexpectedly remains valid");
if (JSON.stringify(law.restored) !== JSON.stringify(law.before)) throw new Error("restoration is not exact");
console.log("Compound geometry fixture: both endpoints coplanar, both intermediate states invalid, restoration exact.");
