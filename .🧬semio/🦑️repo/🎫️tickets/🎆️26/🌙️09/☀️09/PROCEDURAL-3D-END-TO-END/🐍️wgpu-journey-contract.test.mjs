import { describe, expect, it } from "bun:test";
import fixture from "./🐍️wgpu-journey-contract.json";
import drawCases from "./🐍️wgpu-draw-cases.json" with {type:"json"};
import drawSchema from "./🐍️wgpu-draw-cases.schema.json" with {type:"json"};
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { addGenerationPassed, importedGraphAnchor, liveMeshSurfaces, parseWorld3dTraces, publishedExampleEvidence, viewerPublished } from "./🐍️wgpu-journey-contract.mjs";

describe("WGPU journey evidence", () => {
  it("only accepts a live surface with current instances", () => {
    for (const row of fixture.liveScene) expect(liveMeshSurfaces({ [row.trace]: { instances: 1, draws: 1, meshesHead: "[mesh]" } }, row.windows, { [row.trace]: { sceneInstances: row.instances, sceneDraws: 1 } }).length > 0).toBe(row.expected);
    const history = ['world3d surface=procedural-preview draws=1 instances=1 meshesHead="[mesh]"', 'world3d surface=procedural-preview draws=0 instances=0 meshesHead="[]"'];
    expect(liveMeshSurfaces(parseWorld3dTraces(history, 1), ["procedural-preview"], { "procedural-preview": { sceneInstances: 1 } })).toEqual([]);
  });
  it("requires fresh actual draws for the mounted surface",()=>{
    expect(new Ajv().validate(drawSchema,drawCases)).toBe(true);
    const db=new Database(":memory:");try{for(const row of drawCases){const oracle=db.query("select exists(select 1 from json_each(?1) where value=?2) and ?5>0 and ((?3>0 and ?4>0) or (?6>0 and ?7>0)) as ok").get(JSON.stringify(row.windows),row.surface,row.instances,row.draws,row.sceneDraws,Number(row.allowLines??false),row.lines??0).ok;const actual=liveMeshSurfaces({[row.surface]:{instances:row.instances,draws:row.draws,lines:row.lines??0,meshesHead:"[mesh]"}},row.windows,{[row.surface]:{sceneInstances:row.instances,sceneDraws:row.sceneDraws}},{allowLines:row.allowLines??false}).length>0;expect(actual).toBe(row.accepted);expect(Number(actual)).toBe(oracle);}}finally{db.close();}
  });
  it("counts translucent and material mesh passes after the observation boundary",()=>{
    const lines=['world3d surface=procedural-preview draws=1 instances=1 meshesHead="[old]"','world3d surface=procedural-preview draws=0 translucent=1 materials=0 instances=1 meshesHead="[new]"'];
    const stats={"procedural-preview":{sceneInstances:1,sceneDraws:1}};
    expect(liveMeshSurfaces(parseWorld3dTraces(lines,1),["procedural-preview"],stats)[0]?.draws).toBe(1);
    expect(liveMeshSurfaces(parseWorld3dTraces(lines,2),["procedural-preview"],stats)).toEqual([]);
  });
  it("accepts a wire line pass without inventing mesh instances",()=>{
    const trace=parseWorld3dTraces(['world3d surface=procedural-preview draws=0 translucent=0 materials=0 instances=0 lines=1 meshesHead="[wire]"']);
    const stats={"procedural-preview":{sceneInstances:0,sceneDraws:1}};
    expect(liveMeshSurfaces(trace,["procedural-preview"],stats,{allowLines:true}).length).toBe(1);
    expect(liveMeshSurfaces(trace,["procedural-preview"],stats)).toEqual([]);
  });
  it("anchors after the first imported graph while checking the latest graph",()=>{
    const graph='wgpu node-graph geometry surface=procedural-main "imported-source" "imported-geometry" "imported-preview"';
    expect(importedGraphAnchor([graph,'world3d surface=procedural-preview draws=1',graph],0)).toBe(0);
    expect(importedGraphAnchor([graph,'wgpu node-graph geometry surface=procedural-main "other"'],0)).toBe(-1);
    expect(importedGraphAnchor([graph,'wgpu node-graph geometry surface=procedural-main "other"',graph],0)).toBe(2);
    expect(importedGraphAnchor([graph],1)).toBe(-1);
  });
  it("requires viewer publication and its window", () => {
    for (const row of fixture.viewer) expect(viewerPublished([`shell session switch ${JSON.stringify({ step: row.step, app: row.app })}`], row.window ? ["procedural-view-preview"] : [])).toBe(row.expected);
  });
  it("requires the authored mesh identity, roles and bounds in the addressed surface", () => {
    const { oracle, surface } = fixture.publication;
    expect(publishedExampleEvidence(oracle, { surfaces: [surface] }, "procedural-preview").ok).toBe(true);
    expect(publishedExampleEvidence(oracle, { surfaces: [{ ...surface, meshes: [{ ...surface.meshes[0], id: "old" }] }] }, "procedural-preview").ok).toBe(false);
    expect(publishedExampleEvidence(oracle, { surfaces: [surface] }, "procedural-view-preview").ok).toBe(false);
    expect(publishedExampleEvidence(oracle, { surfaces: [{ ...surface, bboxMax: [2, 1, 1] }] }, "procedural-preview").ok).toBe(false);
    expect(publishedExampleEvidence(oracle, null, "procedural-preview").ok).toBe(false);
  });
  it("requires delivered targeted add, a new generation and stable geometry", () => {
    for (const row of fixture.add) expect(addGenerationPassed({ delivered: row.delivered, hitUnderPointer: row.hit ? { id: "generation.add-generation" } : null }, ["generation.generation-1"], row.added ? ["generation.generation-1", "generation.generation-2"] : ["generation.generation-1"], row.stable)).toBe(row.expected);
  });
});
