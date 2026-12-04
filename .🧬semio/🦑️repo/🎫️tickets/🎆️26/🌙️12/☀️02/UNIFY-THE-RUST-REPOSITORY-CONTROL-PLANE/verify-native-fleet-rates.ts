/** 🧪️ Compares native and Bun fleet rates through separate CLI processes on the same isolated ring bytes. */
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import Ajv from "ajv";
import { closeMetricsRingsV1, openMetricsRingsV1, recordSampleV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts";

const checkout = resolve(process.argv[2]!);
const native = resolve(process.argv[3]!);
const module = join(checkout, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const schema = read(join(module, "🧬️schema/🔣️.json"));
const policy = schema.definitions.Policy.const;
const fixture = read(join(module, "🧪️tests/🧫️fixtures/native-rates.json"));
const valid = new Ajv({ strict: false }).compile({ ...schema, $ref: "#/definitions/Selection" });
const source = `import {runFleetCliV1} from ${JSON.stringify(join(module,"⌨️command/🟦️.ts"))};
process.exitCode = await runFleetCliV1(process.cwd(),Bun.argv.slice(1),process.env,line=>console.log(line));`;
const generated = join(import.meta.dirname,"🗑️generated");
const testRoot = mkdtempSync(join(generated,"fr-"));
const stores = {
    online: join(testRoot,"live"),
    missing: join(testRoot,"missing"),
    empty: join(testRoot,"empty"),
    "": ""
};
mkdirSync(stores.empty);
const fixed = Math.floor(Date.now()/60_000)*60_000;
const options = Object.keys(fixture.origins).map(origin => [origin, fixture.origins[origin]] as const);
for (const [origin, row] of options) {
    const directory = join(stores.online,"v1","origins",origin,"metrics");
    mkdirSync(directory,{recursive:true});
    const handle = openMetricsRingsV1({directory,ids:policy.rates.metrics,tiers:[{id:"t0",bucketMs:60_000,buckets:180}]});
    try {
        for (const [age,value] of row.samples) {
            assert.equal(recordSampleV1(handle,fixed-age*1000,{[fixture.metric]:value}).accepted,1);
        }
    } finally { closeMetricsRingsV1(handle); }
}

const env = { ...process.env, SEMIO_WORKSPACE_ROOT:checkout, SEMIO_RUN_DIRECTORY:generated };
function run(engine: "native"|"bun", root: string, language: string, json: boolean) {
    const options = ["status","--section=rates",...(json?["--json"]:[])];
    const command = engine==="native"?[native,"fleet",...options]:[process.execPath,"--eval",source,"--",...options];
    const capture = spawnSync(command[0]!,command.slice(1),{cwd:checkout,env:{...env,SEMIO_LANGUAGE:language,SEMIO_FLEET_STORE_ROOT:root},
        encoding:"utf8",timeout:18000});
    assert.equal(capture.error,undefined);
    let output: any = capture.stdout;
    if (json && output) {
        output = JSON.parse(output);
        assert.ok(valid(output),JSON.stringify(valid.errors));
        delete output.atMs;
    }
    return { exit:capture.status, output, error:capture.stderr.trim() };
}

try {
    for (const language of ["en","de"]) {
        for (const json of [true,false]) {
            const roster = run("native",stores.online,language,json);
            assert.deepEqual(roster,run("bun",stores.online,language,json));
            assert.equal(roster.exit,0);
            if (json) {
                const rates = roster.output.sections.rates;
                assert.deepEqual(rates.windowsSeconds,fixture.windowsSeconds);
                assert.deepEqual(rates.fleet[fixture.metric],fixture.fleet);
                for (const [origin,row] of options) assert.deepEqual(rates.origins[origin][fixture.metric],row.totals);
            }
            for (const row of fixture.degraded) {
                const root = stores[row.root as keyof typeof stores];
                const nativeResult = run("native",root,language,json);
                assert.deepEqual(nativeResult,run("bun",root,language,json));
                assert.equal(nativeResult.exit,row.exit);
            }
        }
    }
    assert.equal(run("native",stores.missing,"en",true).exit,1);
    mkdirSync(stores.missing);
    assert.equal(run("native",stores.missing,"en",true).exit,0);
    for(let index=0;index<=schema.definitions.NativeRatesReadPolicy.const.maximumOrigins;index++){
        mkdirSync(join(stores.online,"v1","origins",`zz-${String(index).padStart(4,"0")}`));
    }
    for(const language of ["en","de"] as const){
        const partial=run("native",stores.online,language,true);
        assert.equal(partial.exit,0);
        assert.deepEqual(partial.output.sections.rates.fleet[fixture.metric],fixture.fleet);
        assert.ok(partial.error.startsWith(fixture.partialLabels[language]),partial.error);
    }
    console.log("native and Bun rate windows, bilingual output, closed JSON selection, missing/empty/disabled store, reopening and partial diagnostics passed");
} finally { rmSync(testRoot,{recursive:true}); }
