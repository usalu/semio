import {expect,test} from "bun:test";
import {BoundedDiagnosticsV1,cargoArtifactTempfailEvidenceV1} from "../🟦️.ts";
import vectors from "./component-tempfail.json" with {type:"json"};
import {componentPassTempfailOnlyV1} from "../🧯️warden-retry/🟦️.ts";

const clean={cancelled:false,driverFailed:false,stageFailed:false,jobFailed:false};
const scan=(lines:readonly string[])=>{const diagnostics=new BoundedDiagnosticsV1(null,()=>{},0,0);for(const line of lines)diagnostics.line(line);return diagnostics;};
const tempfail=[
 "[unit-cache] [admission-tempfail] NOT RUN (capacity, retry later): parent memory wait limit reached for semio_framework_schema_registry, not a compile error, after 145 s / NICHT AUSGEFÜHRT",
 "error: could not compile `semio-framework-schema-registry` (lib)",
 "Caused by:",
 "  process didn't exit successfully: `rustc-wrapper rustc --crate-name semio_framework_schema_registry` (exit status: 75)"
];

test("a component pass whose only failed units were not run for capacity carries the typed tempfail evidence",()=>{
 expect(cargoArtifactTempfailEvidenceV1(scan(tempfail),101,false,false)).toEqual({version:1,kind:"cargo-admission-tempfail",status:101});
});

test("a compile error beside a not-run unit, a cancelled run or another exit status never carries the evidence",()=>{
 expect(cargoArtifactTempfailEvidenceV1(scan([...tempfail,"error[E0425]: cannot find value `x` in this scope"]),101,false,false)).toBeUndefined();
 expect(cargoArtifactTempfailEvidenceV1(scan([...tempfail,"  process didn't exit successfully: `rustc` (exit status: 1)"]),101,false,false)).toBeUndefined();
 expect(cargoArtifactTempfailEvidenceV1(scan(tempfail),101,true,false)).toBeUndefined();
 expect(cargoArtifactTempfailEvidenceV1(scan(tempfail),1,false,false)).toBeUndefined();
});

test("the component build runs again only when every failed pass was tempfail-only and nothing else failed",()=>{
 expect(componentPassTempfailOnlyV1([true],clean)).toBe(true);
 expect(componentPassTempfailOnlyV1([true,true],clean)).toBe(true);
 expect(componentPassTempfailOnlyV1([],clean)).toBe(false);
 expect(componentPassTempfailOnlyV1([true,false],clean)).toBe(false);
 for(const key of Object.keys(clean))expect(componentPassTempfailOnlyV1([true],{...clean,[key]:true})).toBe(false);
});

test("the shared vectors of the Rust twin decide tempfail-only the same way",()=>{
 for(const row of vectors.cases)expect(componentPassTempfailOnlyV1(row.failed,{cancelled:row.cancelled,driverFailed:row.driverFailed,stageFailed:row.stageFailed,jobFailed:row.jobFailed})).toBe(row.tempfailOnly);
});
