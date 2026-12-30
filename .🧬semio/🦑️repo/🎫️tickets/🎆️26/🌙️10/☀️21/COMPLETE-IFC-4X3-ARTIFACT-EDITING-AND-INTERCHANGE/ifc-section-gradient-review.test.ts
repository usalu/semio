/** 🔍 Review source continuity under oversized authored precision. */
import {expect,test} from "bun:test";import {resolve} from "node:path";import {pathToFileURL} from "node:url";import {root} from "./ifc-straight-sectioned-solid-fixture.ts";import "./ifc-section-gradient-mesh-preload.ts";
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href),{extractIfc4x3Triangles}=await import(pathToFileURL(resolve(root,"🚪️io/geometry.ts")).href);const original=await Bun.file(resolve(root,"🧪️fixtures/official/sectioned-solid-horizontal.ifc")).text();
test("large precision cannot silently admit a five metre broken alignment",async()=>{const broken=original.replace("3, 1.E-4, #14, #16","3, 10., #14, #16").replace("#72 = IFCCARTESIANPOINT((549.662851380011, -7.48795505445));","#72 = IFCCARTESIANPOINT((554.662851380011, -7.48795505445));");expect(broken).not.toBe(original);const result=await extractIfc4x3Triangles(await parseIfc4x3Step(broken));console.log("extentDiagnostics",JSON.stringify(result.diagnostics.filter((d:{entityIds:bigint[]})=>d.entityIds.includes(116n)),(_k,v)=>typeof v==="bigint"?v.toString():v));expect(result.artifact.some((m:{entityId:bigint})=>m.entityId===116n)).toBe(false);expect(result.diagnostics.some((d:{entityIds:bigint[]})=>d.entityIds.includes(116n))).toBe(true)});

function kinked(){let input=original;for(const [a,b] of [
["#54 = IFCCOMPOSITECURVE((#55, #63, #71, #1201), .U.);","#54 = IFCCOMPOSITECURVE((#55, #63, #1201), .U.);"],
["IFCLENGTHMEASURE(400.), #59","IFCLENGTHMEASURE(500000000.), #59"],
["#63 = IFCCURVESEGMENT(.CONTSAMEGRADIENTSAMECURVATURE., #66, IFCLENGTHMEASURE(0.), IFCLENGTHMEASURE(150.), #67);","#63 = IFCCURVESEGMENT(.CONTSAMEGRADIENTSAMECURVATURE., #66, IFCLENGTHMEASURE(0.), IFCLENGTHMEASURE(500000000.), #59);"],
["#64 = IFCCARTESIANPOINT((400., 0.));","#64 = IFCCARTESIANPOINT((500000000., 0.));"],
["#65 = IFCDIRECTION((1., 0.));","#65 = IFCDIRECTION((1., 5.E-9));"],
["#1202 = IFCCARTESIANPOINT((0881.65153753789, -211.03194929054));","#1202 = IFCCARTESIANPOINT((1000000000., 2.5));"],
["#1203 = IFCDIRECTION((0.58168308946, -0.81341550478));","#1203 = IFCDIRECTION((1., 5.E-9));"],
["#79 = IFCGRADIENTCURVE((#80, #88, #96, #2101), .U., #54, $);","#79 = IFCGRADIENTCURVE((#80, #2101), .U., #54, $);"],
["IFCLENGTHMEASURE(450.000218741065), #84","IFCLENGTHMEASURE(1000000000.), #84"],
["#82 = IFCDIRECTION((9.99999500000375E-1, -9.99999499995919E-4));","#82 = IFCDIRECTION((1., 0.));"],
["#2102 = IFCCARTESIANPOINT((950., 149.7));","#2102 = IFCCARTESIANPOINT((1000000000., 150.));"],
["#2103 = IFCDIRECTION((9.99999901234583E-1, 4.44444400554072E-4));","#2103 = IFCDIRECTION((1., 0.));"],
["IFCLENGTHMEASURE(300.), $, $, $, #79","IFCLENGTHMEASURE(0.), $, $, $, #79"],
["IFCLENGTHMEASURE(600.), $, $, $, #79","IFCLENGTHMEASURE(1000000000.), $, $, $, #79"],
] as const){expect(input).toContain(a);input=input.replace(a,b)}return input}
test("small accepted tangent mismatch cannot shortcut a long polyline beyond chord tolerance",async()=>{const result=await extractIfc4x3Triangles(await parseIfc4x3Step(kinked())),mesh=result.artifact.find((m:{entityId:bigint})=>m.entityId===116n);expect(!mesh||mesh.positions.length>8).toBe(true)});

test("cancellation after section evaluator has started cannot publish a partial mesh",async()=>{const controller=new AbortController();let interrupted=false;const snapshot=await parseIfc4x3Step(original);await expect(extractIfc4x3Triangles(snapshot,{signal:controller.signal,batchSize:1,progress:(entry:{phase:string;completed:number})=>{if(entry.phase==="sectioned-solid"&&entry.completed>4){interrupted=true;controller.abort()}}})).rejects.toMatchObject({code:"io.cancelled"});expect(interrupted).toBe(true)});

test("profile extent cannot amplify accepted angular discontinuity beyond absolute tolerance",async()=>{const before="#20 = IFCCARTESIANPOINTLIST2D(((-4., 0.), (-5., -1.), (5., -1.), (4., 0.)), $);",after="#20 = IFCCARTESIANPOINTLIST2D(((-400000000., 0.), (-500000000., -100000000.), (500000000., -100000000.), (400000000., 0.)), $);",input=kinked().replaceAll("500000000.","1.").replaceAll("1000000000.","2.").replace("(2., 2.5)","(2., 5.E-9)").replace(before,after.replaceAll("400000000.","8000000.").replaceAll("500000000.","10000000.").replaceAll("100000000.","2000000."));expect(input).not.toContain(before);const result=await extractIfc4x3Triangles(await parseIfc4x3Step(input),{curveSampling:{relativeChordError:0,absoluteChordErrorMetres:0.001}});console.log("extentDiagnostics",JSON.stringify(result.diagnostics.filter((d:{entityIds:bigint[]})=>d.entityIds.includes(116n)),(_k,v)=>typeof v==="bigint"?v.toString():v));expect(result.artifact.some((m:{entityId:bigint})=>m.entityId===116n)).toBe(false);expect(result.diagnostics.some((d:{entityIds:bigint[]})=>d.entityIds.includes(116n))).toBe(true)});
