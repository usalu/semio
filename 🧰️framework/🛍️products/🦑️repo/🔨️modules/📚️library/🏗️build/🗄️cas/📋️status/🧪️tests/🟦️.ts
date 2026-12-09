import {expect, spyOn, test} from "bun:test";
import {mkdtempSync, mkdirSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runCasCommandV1} from "../../⌨️command/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import expected from "./💬️expected.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import Ajv from "ajv";
import {runCacheLedgerCommandV1} from "../../../🧹️cache-gc/⌨️command/🟦️.ts";
import {cacheRunnerPortsV1} from "../../../🧹️cache-gc/🏃️runner/🟦️.ts";
import type {CasPartitionV1} from "../../🌡️partition/🟦️.ts";

const valid = new Ajv().compile(schema);

for (const row of fixture.cases) test(row.name, async () => {
    const directory = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "cas-status-"));
    const root = join(directory, "cas");
    const now = spyOn(Date,"now").mockReturnValue(fixture.nowMs);
    try {
        mkdirSync(join(root, "v1"), {recursive:true});
        if (row.census) writeFileSync(join(root, "v1", "census.json"), JSON.stringify(fixture.census));
        if (row.hint) writeFileSync(join(root, "v1", "usage.json"), JSON.stringify(row.hint));
        const source = {workspace:directory,environment:{SEMIO_CAS_ROOT:root},partition:() => row.partition as CasPartitionV1 | undefined};
        const output:string[] = [];
        const ports = {signal:new AbortController().signal,progress:async () => {}};
        expect(await runCasCommandV1(["status", "--json", "--language="+row.language], {...source,write:line=>output.push(line)}, ports)).toBe(0);
        const parsed = JSON.parse(output[0]!);
        expect(parsed.effectiveCapBytes).toBe(row.effectiveCapBytes);
        expect(parsed.holders.length).toBe(row.holders);
        expect(parsed.root).toBe(root);
        expect(valid(parsed)).toBe(true);
        const {census,...fields} = parsed;
        expect(census).toEqual(row.census ? fixture.census : null);
        const oracle = expected[row.name as keyof typeof expected];
        expect({...fields,root:"/cas"}).toEqual(oracle.json);
        output.length = 0;
        expect(await runCacheLedgerCommandV1(["cas","status"], {...source,environment:{...source.environment,SEMIO_LANGUAGE:row.language},write:line=>output.push(line)}, cacheRunnerPortsV1({...ports,exclusive:async()=>({release:()=>{}})}))).toBe(0);
        expect(output[0]?.replace(root,"/cas")).toBe(oracle.text);
    } finally { now.mockRestore(); rmSync(directory, {recursive:true,force:true}); }
});
