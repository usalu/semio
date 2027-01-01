/** 🪞 Composes sign-general rectangle proof over the exact existing ticket source. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
export const rectanglePath=resolve(import.meta.dirname,"ifc-authored-rectangle.ts");
/** 🧷 Retains all original face, boundary and graph guards. */
export function signedRectangleSource(){
 let s=readFileSync(rectanglePath,"utf8");assert.equal(createHash("sha256").update(s).digest("hex"),"59c3bf4d0d3c21e698b9f338a47cdd1641e921309a83a9e5cd39a063115321b8");
 s='import {signedControlBounds} from "./ifc-authored-signed.ts";\n'+s;
 const before='if(separation<=0n)throw Error("rectangle.transverse");',before2='if(d<=0n)throw Error("rectangle.monotonicity");';
 assert.equal(s.split(before).length,2);assert.equal(s.split(before2).length,2);s=s.replace(before,"").replace(before2,"");
 const old='const minimum=(values:bigint[])=>values.reduce((a,b)=>a<b?a:b);',next='const bounds=signedControlBounds(derivatives,separations);';assert.equal(s.split(old).length,2);s=s.replace(old,next);
 s=s.replace('derivativeMin:String(minimum(derivatives)),separationMin:String(minimum(separations)),','derivativeSign:bounds.derivativeSign,separationSign:bounds.separationSign,derivativeMin:String(bounds.derivativeMin),separationMin:String(bounds.separationMin),');
 return s;
}
