import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {METRICS_RUNTIME_FILE_V1,METRICS_RUNTIME_SOURCE_V1,metricsRuntimeTextV1} from "../../🗜️runtime/🟦️.ts";

test("the checked-in compact metrics catalogue is exactly what the generator writes",()=>{
 expect(readFileSync(METRICS_RUNTIME_FILE_V1,"utf8")).toBe(metricsRuntimeTextV1());
});

test("the compact metrics catalogue carries every authored metric row with its labels in every language",()=>{
 const authored=JSON.parse(readFileSync(METRICS_RUNTIME_SOURCE_V1,"utf8")).metrics;
 expect(JSON.parse(readFileSync(METRICS_RUNTIME_FILE_V1,"utf8")).metrics).toEqual(authored);
 expect(authored.length).toBeGreaterThan(0);
});
