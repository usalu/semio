import {expect, test} from "bun:test";
import {planDotnetUnitsV1} from "../../🟦️.ts";
import {readUnitsPolicyV1} from "../../../🕸️graph/🟦️.ts";
import policy from "../../../🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import action from "../🔣️.json" with {type:"json"};

test("MSBuild literal source declarations survive the indexed inventory boundary", () => {
  const {project,text,expected}=fixture.generatedPlan;
  const {graph}=planDotnetUnitsV1({files:[project],read:path=>{expect(path).toBe(project);return text;}},{
    policy:readUnitsPolicyV1(policy),toolchain:"dotnet 8.0.421"});
  expect(graph.units[0]!.sources).toEqual(expected);
});

test("graph-widening configuration vectors follow the shared element rule", () => {
  const element=new RegExp(`<(?:${action.definitions.Rules.const.graphElements.join("|")})\\b`,"iu");
  for (const {name,text,refused} of fixture.configurations)
    expect(/\.(?:csproj|props|targets)$/iu.test(name)&&element.test(text.replace(/<!--[\s\S]*?-->/gu,"")),name).toBe(refused);
});
