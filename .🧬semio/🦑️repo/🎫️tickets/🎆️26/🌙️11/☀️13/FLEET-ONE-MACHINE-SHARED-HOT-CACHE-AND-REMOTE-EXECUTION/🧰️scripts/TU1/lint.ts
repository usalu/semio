import {limitsRunV1,limitsFormatV1} from "/Users/ueli/semio-wave-sp/1205/TU1/ov/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🟦️.ts";
const root=process.argv[2]!;
const report=await limitsRunV1(root,["🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml"],{peaks:new Map(),telemetry:root+"/none"});
for(const line of limitsFormatV1(report,"en"))console.log(line.slice(0,420));
