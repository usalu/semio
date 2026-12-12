import {browserHandoffDecisionV1} from "./browser-grant-handoff-model.ts";
import fixture from "./browser-grant-handoff-fixture.json" with {type:"json"};
import schema from "./browser-grant-handoff-schema.json" with {type:"json"};
import Ajv from "ajv/dist/2020";
import {Database} from "bun:sqlite";
import assert from "node:assert/strict";
const validate=new Ajv({strict:false}).compile(schema);
using db=new Database(":memory:");
const oracle=db.query(`WITH x AS (SELECT json(?) AS j), facts AS (SELECT j, json_extract(j,'$.current') AS current, json_extract(j,'$.build') AS build, json_extract(j,'$.service') AS service,
 json_extract(j,'$.owner')=json_extract(j,'$.witnessOwner') AND json_extract(j,'$.pid')=json_extract(j,'$.witnessPid') AND json_extract(j,'$.boot')=json_extract(j,'$.witnessBoot') AND json_extract(j,'$.started')=json_extract(j,'$.witnessStarted') AND json_extract(j,'$.cut')=json_extract(j,'$.witnessCut') AND json_extract(j,'$.fenced')=1 AND json_extract(j,'$.cancelled')=0 AS owned FROM x), verdict AS (SELECT *, CASE
 WHEN NOT owned THEN 'retain'
 WHEN json_extract(j,'$.operation')='rebuild' AND json_extract(j,'$.phase')='serving' THEN CASE WHEN json_extract(j,'$.admitted')=1 THEN 'build' ELSE 'wait' END
 WHEN json_extract(j,'$.operation')='serve' AND json_extract(j,'$.phase')='building' AND json_extract(j,'$.ready')=1 AND json_extract(j,'$.artifacts')=1 AND json_extract(j,'$.workers')=0 AND json_extract(j,'$.pending')=0 AND json_extract(j,'$.sampleComplete')=1 AND json_extract(j,'$.samplesStable')=1 AND json_extract(j,'$.sampleCount')>=json_extract(j,'$.minimumSamples') AND json_extract(j,'$.sample')>0 AND json_extract(j,'$.sampleEpoch')=json_extract(j,'$.epoch') AND json_extract(j,'$.sampleAt')<=json_extract(j,'$.now') AND json_extract(j,'$.now')-json_extract(j,'$.sampleAt')<=json_extract(j,'$.maxAge') AND service>=json_extract(j,'$.minimum') AND service>=json_extract(j,'$.sample')+json_extract(j,'$.margin') AND service<=current THEN 'serve'
 ELSE 'retain' END AS decision FROM facts) SELECT decision,CASE decision WHEN 'serve' THEN service WHEN 'build' THEN max(current,build) ELSE current END AS reserved FROM verdict`);
for(const row of fixture.cases){const input={...fixture.base,...row.change};assert.ok(validate(input),JSON.stringify(validate.errors));const actual=browserHandoffDecisionV1(input as Parameters<typeof browserHandoffDecisionV1>[0]);const independent=oracle.get(JSON.stringify(input));assert.deepEqual(actual,{decision:row.decision,reserved:row.reserved},row.name);assert.deepEqual(actual,independent,row.name);}
assert.equal(validate({...fixture.base,unexpected:true}),false);
console.log(JSON.stringify({cases:fixture.cases.length,schema:"closed",oracle:"sqlite"}));
