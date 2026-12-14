import schema from "./🧬️schema/serial-growth.json" with {type:"json"};

/** 🧩️ Selects serial unit growth only for the declared prepared request and explicit local resource settings. */
export function preparedSerialCompilerGrowthV1(request:Readonly<{variant:string;renderer?:string;profile:string}>,environment:Readonly<Record<string,string|undefined>>):boolean{
 const policy=schema.definitions.Policy.const;
 return environment.CARGO_BUILD_JOBS===policy.jobs&&environment.SEMIO_OFFLOAD===policy.offload&&policy.variants.some(row=>row.variant===request.variant&&(!("renderer" in row)||row.renderer===request.renderer)&&(!("profile" in row)||row.profile===request.profile));
}
