import {readdirSync} from "node:fs";
import {EXAMPLES_DIR,readExampleFixture} from "./🐍️example-fixtures.mjs";

/** 📋️ Requires a closed exact set of declared example IDs and fixture IDs. */
export function exactExampleRoster(authored,fixtures) {
 const valid = rows => Array.isArray(rows) && rows.length > 0 && rows.every(id=>typeof id==="string" && /^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(id)) && new Set(rows).size===rows.length;
 return valid(authored) && valid(fixtures) && authored.length===fixtures.length && authored.every(id=>fixtures.includes(id));
}

/** 🧮️ Requires the geometry evidence fields the mounted oracle consumes. */
export function validExampleFixture(row) {
 const vector=value=>Array.isArray(value)&&value.length===3&&value.every(Number.isFinite);
 const nonnegative=value=>Number.isFinite(value)&&value>=0;
 return !!row && row.schema==="s.procedural.generation3d.example-geometry/v1" && typeof row.example==="string" && [row.preview?.node,row.preview?.channel,row.preview?.kind].every(value=>typeof value==="string"&&value.length>0) && nonnegative(row.tessellationTolerance) && [row.expect,row.delivery].every(value=>value&&vector(value.boundingBoxMin)&&vector(value.boundingBoxMax)&&nonnegative(value.boundingBoxTolerance)) && Number.isSafeInteger(row.delivery.meshes) && row.delivery.meshes>0 && row.delivery.meshRoles && typeof row.delivery.meshRoles==="object" && nonnegative(row.delivery.minTriangles) && nonnegative(row.delivery.minEdgeSegments);
}

/** 🧾️ Refuses absent, malformed, duplicated or undeclared authored geometry fixtures. */
export function requireLiveExampleRoster(authored) {
 if(!Array.isArray(authored)) throw Error("Declared Generation3D examples required");
 const entries=readdirSync(EXAMPLES_DIR),fixtures=[];
 for(const entry of entries){
  const matching=authored.filter(id=>typeof id==="string" && entry.endsWith(id));
  const row=readExampleFixture(entry);
  if(matching.length && (!validExampleFixture(row) || !matching.includes(row.example))) throw Error("Malformed or missing authored example fixture: "+entry);
  if(row!==null){if(!validExampleFixture(row)) throw Error("Malformed example fixture: "+entry);fixtures.push(row.example);}
 }
 if(!exactExampleRoster(authored,fixtures)) throw Error("Generation3D example fixtures differ from declared catalog");
}
