/** 🧪️ Artifact-owned physical transport corpus and independent oracles. */
import {test,expect,afterAll} from "bun:test";
import Ajv from "ajv";
import {Buffer} from "node:buffer";
import fixture from "./🧫️fixtures/🔣️.json";
import {parseFormsJsonValue,formsValueJson} from "./../../🟦️.ts";
import {testFormsResponseExport} from "./../../../📨️response/📤️export/🧪️tests/🟦️.ts";
const oracle=new Ajv({strict:false});
test("Forms JSON and response exports follow the neutral transport corpus",()=>{
 expect(formsValueJson(parseFormsJsonValue(fixture.forms.value))).toBe(fixture.forms.json);
 expect(oracle.compile({const:fixture.forms.value})(JSON.parse(formsValueJson(parseFormsJsonValue(fixture.forms.value))))).toBe(true);
 testFormsResponseExport();
});
afterAll(()=>{});

import * as owner from "../../../../../../../../../../🟦️.ts";
import {sharedFormEnvelope,openSharedForm} from "../../../../../../🔗️sharing/🟦️.ts";
import {exportResponses} from "../../../📨️response/📤️export/🟦️.ts";
import precision from "./🧫️fixtures/🔣️precision.json";

test("public artifact text and response exports preserve exact integers",async()=>{
 expect(typeof owner.parseFormsJsonArtifactText).toBe("function");
 const document=await owner.parseFormsJsonArtifactText(precision.artifact);
 expect(document.definition.steps[0]!.blocks[0]!.default).toEqual({kind:"unsigned",value:9007199254740993n});
 const encoded=owner.formsArtifactJsonText(document);
 expect(encoded).toContain(`"default":${precision.answer}`);
 expect(encoded).toContain(`"value":${precision.answer}`);
 expect(await owner.parseFormsJsonArtifactText(encoded)).toEqual(document);
 const form={title:document.title,definition:document.definition};
 expect(await openSharedForm(sharedFormEnvelope(form).payload,{})).toEqual(form);
 const json=exportResponses(document.definition,document.responses,"json");
 expect(json).toContain(`"value":${precision.answer}`);
 expect(JSON.parse(json)[0].score.points).toBe(precision.score);
 expect(exportResponses(document.definition,document.responses,"csv")).toContain(precision.answer);
});

test("response text preserves large values and distinct scores",async()=>{
 const control={maximumBytes:10000,maximumNodes:1000,maximumDepth:64,chunk:4096,cancelled:()=>false,progress:()=>{},yield:async()=>{}};
 const {readFormsJsonText,parseFormsJsonArtifact}=await import("../../🟦️.ts");
 const document=parseFormsJsonArtifact(await readFormsJsonText(precision.artifact,control));
 const json=exportResponses(document.definition,document.responses,"json");
 expect(json).toContain(`"value":${precision.answer}`);
 expect(JSON.parse(json)[0].score.points).toBe(precision.score);
 expect(exportResponses(document.definition,document.responses,"csv")).toContain(precision.answer);
});
