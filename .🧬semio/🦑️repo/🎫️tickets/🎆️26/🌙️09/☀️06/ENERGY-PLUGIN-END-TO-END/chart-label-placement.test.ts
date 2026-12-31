import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import cases from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/📈️chart-readout/viewport.json";
import { chartLabelPlacementV1 } from "./chart-label-placement.ts";
const schema={type:"object",required:["name","width","height","x","y"],additionalProperties:false,properties:{name:{type:"string"},width:{type:"number",exclusiveMinimum:0},height:{type:"number",exclusiveMinimum:0},x:{type:"number"},y:{type:"number"}}};
test("label maximum bounds fit the viewport independently of marker position",()=>{
 const validate=new Ajv().compile(schema),db=new Database(":memory:");
 const within=db.query("select ? >= 0 and ? >= 0 and ? + ? <= ? and ? + ? <= ? as fits");
 try{for(const row of cases){expect(validate(row)).toBe(true);const p=chartLabelPlacementV1(row.x,row.y,row.width,row.height);const left=row.x+(p.left??(-p.right!-p.maxWidth)),top=row.y+(p.top??(-p.bottom!-p.maxHeight));const oracle=within.get(left,top,left,p.maxWidth,row.width,top,p.maxHeight,row.height) as {fits:number};expect(oracle.fits).toBe(1);expect(p.maxWidth).toBeGreaterThan(0);expect(p.maxHeight).toBeGreaterThan(0);expect(p.maxWidth).toBeLessThanOrEqual(256)}}finally{db.close()}
});
