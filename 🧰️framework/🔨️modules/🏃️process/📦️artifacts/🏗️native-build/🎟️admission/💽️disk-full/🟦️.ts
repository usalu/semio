import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 🏷️ The typed cause of a native artifact build whose compiler ran out of disk. */
export type CargoCompilerDiskFullEvidenceV1=Readonly<{version:1;kind:"cargo-compiler-disk-full"}>;

/** 🧾️ Builds the typed evidence that the failed Cargo run showed a full disk in its bounded diagnostics.
 * @see ../🧬️schema/🔣️.json */
export function cargoCompilerDiskFullEvidenceV1():CargoCompilerDiskFullEvidenceV1{
 const shape=schema.definitions.CargoCompilerDiskFullEvidenceV1.properties;
 return Object.freeze({version:shape.version.const as CargoCompilerDiskFullEvidenceV1["version"],kind:shape.kind.const as CargoCompilerDiskFullEvidenceV1["kind"]});
}

/** 🔎️ Recognizes the typed evidence by its exact shape (no other fields, the constants of the schema). */
export function isCargoCompilerDiskFullEvidenceV1(value:unknown):value is CargoCompilerDiskFullEvidenceV1{
 const row=value as Record<string,unknown>|null,expected=cargoCompilerDiskFullEvidenceV1() as Record<string,unknown>;
 return typeof value==="object"&&row!==null&&Object.keys(row).length===Object.keys(expected).length&&Object.keys(expected).every(name=>row[name]===expected[name]);
}
