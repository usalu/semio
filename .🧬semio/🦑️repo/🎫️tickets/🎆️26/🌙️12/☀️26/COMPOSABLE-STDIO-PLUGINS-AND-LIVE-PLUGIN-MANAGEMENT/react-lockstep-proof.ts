import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolvePluginLoadOrder, versionSatisfies} from "@semio-tech/framework";
import Ajv from "ajv";
import graphlib from "graphlib";
import semver from "semver";
import {planPluginGroupLoad} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/group-plan.ts";
import {admitsPluginCandidate} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/candidate-dependencies.ts";
const fixture=JSON.parse(await readFile("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🚪️program-retirement/🔁️lockstep.json","utf8"));
const schema=JSON.parse(await readFile("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🚪️program-retirement/🔁️lockstep.schema.json","utf8"));assert(new Ajv({strict:true}).validate(schema,fixture));
const graph=new graphlib.Graph();for(const node of fixture.proposed)graph.setNode(node.pluginId);for(const node of fixture.proposed)for(const edge of node.dependencies)graph.setEdge(edge.pluginId,node.pluginId);assert.deepEqual(graphlib.alg.topsort(graph),fixture.order);
for(const target of [fixture.current[1],fixture.proposed[1]]) {const pin=fixture.proposed[0].dependencies[0].version;assert.equal(versionSatisfies(target.version,pin),semver.satisfies(target.version,pin));}
assert.deepEqual(planPluginGroupLoad(fixture.proposed,["a","b"],new Set(["a","b"]),true).load,fixture.order);
assert.equal(admitsPluginCandidate(fixture.proposed[0],fixture.current),fixture.single.a);assert.equal(admitsPluginCandidate(fixture.proposed[1],fixture.current),fixture.single.b);
assert.deepEqual(resolvePluginLoadOrder(fixture.proposed).errors,[]);
console.log("PASS actual planner and both replacement guards reproduce lockstep refusal");
