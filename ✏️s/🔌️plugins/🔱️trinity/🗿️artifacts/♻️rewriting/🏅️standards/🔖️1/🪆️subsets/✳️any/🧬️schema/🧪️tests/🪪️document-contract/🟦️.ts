/** 🧪️ Rewriting document values agree with the shared value owner and independent JSON Schema validation. */
import assert from "node:assert/strict";
import {parse as parseGraphql,buildASTSchema,coerceInputValue,Kind} from "graphql";
import {frameworkSourceUrl} from "@semio-tech/framework/test/source-text";
import {parsePropertyValueJson} from "@semio-tech/framework/graph/manifest/value";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { mutationMapSchema as mapSchema } from "@semio-tech/framework/replication/mutation/map/schema";
import diffSchema from "../../🔺️diff/🔣️.json" with { type: "json" };
import { parseRewritingDiff } from "../../🔺️diff/🟦️.ts";
import { valueSchema as valueSchema } from "@semio-tech/framework/value/schema";
import vectors from "../../../🧪️tests/🧫️fixtures/🔬️contract/🪪️document-contract/🔣️.json" with { type: "json" };
import artifactSchema from "../../🔣️.json" with { type: "json" };
import snapshotSchema from "../../📸️snapshot/🔣️.json" with { type: "json" };
import { parseRewritingArtifact } from "../../🟦️.ts";
import { parseRewritingSnapshot } from "../../📸️snapshot/🟦️.ts";
import { manifestValueSchema as propertySchema } from "@semio-tech/framework/graph/manifest/value/schema";
import {parseRewritingJsonValue,parseRewritingDiffJsonValue,parseRewritingMutationJsonValue} from "../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🟦️.ts";
import {rewritingToJsonValue} from "../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🟦️.ts";

/** 🪪️ Checks nested dynamic values, exact layout records and rejection of window-owned fields. */
export function testRewritingDocumentContractOracle(): void {
  const ajv = semioSchemaAjvV1({ allErrors: true });
  const specification = JSON.parse(readFileSync(new URL("../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🌳️typed/🔣️.json", import.meta.url), "utf8"));
  const specificationOwner = new URL("../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts", import.meta.url);
  for (const path of specification.schemaDocuments) ajv.addSchema(JSON.parse(readFileSync(new URL(path, specificationOwner), "utf8")));
  for (const schema of [valueSchema, mapSchema, propertySchema, artifactSchema]) if (!ajv.getSchema(schema.$id)) ajv.addSchema(schema);
  const base = { ...specification.snapshot, parameterBindings: {}, ruleLayout: { node: { x: {bits:"3ff0000000000000"}, y: {bits:"4000000000000000"} } } };
  const invalidDynamic: Record<string, unknown> = { undefined, "not-a-number": NaN, "positive-infinity": Infinity, function: () => null };
  for (const [schema, parse] of [[artifactSchema, parseRewritingArtifact], [snapshotSchema, parseRewritingSnapshot]] as const) {
    const validate = ajv.compile(schema);
    for (const value of vectors.validBindings) {
      const input = { ...base, rule: {...base.rule, parameters: base.rule.parameters.map((parameter: any,index: number)=>index===0?{...parameter,default:value}:parameter)}, parameterBindings: { key: value } };
      assert.equal(validate(input), true, JSON.stringify(validate.errors));
      const decoded=parseRewritingJsonValue(input);
      assert.deepEqual(rewritingToJsonValue(parse(decoded)), input);
    }
    for (const vector of vectors.invalidDocuments) {
      const input = { ...base, [vector.field]: vector.value };
      assert.equal(validate(input), false, `schema accepted invalid ${vector.field}`);
      assert.throws(() => parse(input), `parser accepted invalid ${vector.field}`);
    }
    for (const kind of vectors.invalidDynamic) {
      const input = { ...base, parameterBindings: { key: { nested: invalidDynamic[kind] } } };
      assert.equal(validate(input), false, `schema accepted ${kind}`);
      assert.throws(() => parse(input), `parser accepted ${kind}`);
    }
  }
  const validateDiff = ajv.compile(diffSchema);
  const mutations = join(import.meta.dir, "../../../🧪️tests/🧫️fixtures/🧬️mutations");
  const paths = readdirSync(mutations, { recursive: true }).map((path) => String(path).replaceAll("\\", "/")).filter((path) => path.endsWith("/🔺️diff/🔣️.json"));
  assert.ok(paths.length > 0, "Rewriting document contract must validate committed mutation diffs");
  for (const path of paths) {
    const input = JSON.parse(readFileSync(join(mutations, path), "utf8"));
    assert.equal(validateDiff(input), true, JSON.stringify(validateDiff.errors));
    assert.deepEqual(parseRewritingDiffJsonValue(input),parseRewritingDiff(parseRewritingDiffJsonValue(input)));
  }
  const validateMutation=ajv.compile(JSON.parse(readFileSync(new URL("../../🧬️mutations/🔧️change-parameter-binding/🧬️schema/🔣️.json",import.meta.url),"utf8")));
  for (const value of vectors.validBindings.slice(-5)) {
    const expected=parsePropertyValueJson(value);
    const mutation={mutation:"changeParameterBinding",key:"property",newValue:value};
    assert.equal(validateMutation(mutation),true,JSON.stringify(validateMutation.errors));
    assert.deepEqual(parseRewritingMutationJsonValue(mutation),{...mutation,newValue:expected});
    assert.deepEqual(parseRewritingMutationJsonValue({mutation:"setParameterSpec",parameter:{name:"value",kind:"string",default:value}}),{mutation:"setParameterSpec",parameter:{name:"value",kind:"string",default:expected}});
    const diff={parameterBindings:{entries:{property:{precondition:"any",operation:{kind:"set",value}}}}};
    assert.equal(validateDiff(diff),true,JSON.stringify(validateDiff.errors));
    const decoded=parseRewritingDiffJsonValue(diff);
    assert.deepEqual(decoded.parameterBindings?.entries.property?.operation,{kind:"set",value:expected});
    assert.deepEqual(parseRewritingDiff(decoded),decoded);
  }
  const sharedGraphql=readFileSync(frameworkSourceUrl("🔨️modules/🕸️graph/🛂️manifest/🌱️value/🧬️schema/🔗️.graphql"),"utf8");
  const valueGraphql=readFileSync(frameworkSourceUrl("🔨️modules/🌱️value/🧬️schema/🔗️.graphql"),"utf8");
  const definitions=[sharedGraphql,valueGraphql].flatMap(source=>parseGraphql(source).definitions).filter(node=>node.kind===Kind.INPUT_OBJECT_TYPE_DEFINITION||node.kind===Kind.ENUM_TYPE_DEFINITION||node.kind===Kind.SCALAR_TYPE_DEFINITION);
  const mutationInput=parseGraphql(readFileSync(new URL("../../🧬️mutations/🔧️change-parameter-binding/🔗️.graphql",import.meta.url),"utf8")).definitions.find(node=>node.kind===Kind.INPUT_OBJECT_TYPE_DEFINITION);
  assert.ok(mutationInput);definitions.push(mutationInput);
  const graph=buildASTSchema({kind:Kind.DOCUMENT,definitions});
  for(const sample of [{integer:"+000123456789012345678901234567890"},{ref:"asset:/雪\u0000end"},{bytes:[0,1,127,128,255]},{string:"~semio.property/v1~i:1"}])assert.deepEqual({...coerceInputValue(sample,graph.getType("PropertyValueInput") as any) as object},sample);
  const change=coerceInputValue({key:"property",newValue:{bytes:[0,255]}},graph.getType("ChangeParameterBindingInput") as any) as {key:string;newValue:Record<string,unknown>};
  assert.deepEqual({key:change.key,newValue:{...change.newValue}},{key:"property",newValue:{bytes:[0,255]}});
  const proto=readFileSync(frameworkSourceUrl("🔨️modules/🕸️graph/🛂️manifest/🌱️value/🧬️schema/🛰️.proto"),"utf8");
  for(const field of ["string integer = 7;","bytes bytes = 8;","string ref = 9;"])assert.ok(proto.includes(field));
  assert.match(readFileSync(new URL("../../📸️snapshot/🛰️.proto",import.meta.url),"utf8"),/map<string, semio\.framework\.graph\.manifest\.PropertyValue> parameter_bindings/);
  const invalidLayout = { ruleLayout: { entries: [{ key: "node", precondition: "any", operation: { kind: "set", value: null } }] } };
  assert.equal(validateDiff(invalidLayout), false);
  assert.throws(() => parseRewritingDiff(invalidLayout));
}
