/** 🧮️ Prints the derived versus declared canonical test aggregate of the caching project. */
import {readFileSync} from "node:fs";
import {isDeepStrictEqual} from "node:util";
import {deriveCanonicalTestAggregateV1,canonicalTestAggregatePolicyV1 as p} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🗂️suites/🧮️aggregate/🟦️.ts";
const project=JSON.parse(readFileSync(p.manifest,"utf8"));
const expected=deriveCanonicalTestAggregateV1({...project,root:p.root}),actual=project.targets[p.target];
console.log(JSON.stringify({equal:isDeepStrictEqual(actual,expected),keys:[...new Set([...Object.keys(expected),...Object.keys(actual)])].filter(k=>!isDeepStrictEqual(expected[k],actual[k])).map(k=>({k,expected:expected[k],actual:actual[k]}))},null,1));
