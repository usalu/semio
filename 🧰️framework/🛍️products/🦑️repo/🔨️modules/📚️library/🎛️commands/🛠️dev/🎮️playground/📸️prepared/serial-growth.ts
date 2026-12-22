import schema from "./🧬️schema/serial-growth.json" with {type:"json"};

/** 🧩️ Selects serial unit growth only for the declared prepared request and explicit local resource settings. */
export function preparedSerialCompilerGrowthV1(request:Readonly<{variant:string;renderer?:string;profile:string;sourceCutDigest?:string}>,environment:Readonly<Record<string,string|undefined>>):boolean{
 const policy=schema.definitions.Policy.const;
 return environment.CARGO_BUILD_JOBS===policy.jobs&&environment.SEMIO_OFFLOAD===policy.offload&&policy.variants.some(row=>row.variant===request.variant&&(!("renderer" in row)||row.renderer===request.renderer)&&(!("profile" in row)||row.profile===request.profile)&&(!("retained" in row)||row.retained!==true||/^[a-f0-9]{64}$/u.test(request.sourceCutDigest??"")));
}

/** 🧭️ Splits boot only for explicitly declared independent requests with serial compiler growth. */
export function preparedIndependentSerialGrowthV1(request:Readonly<{variant:string;renderer?:string;profile:string;sourceCutDigest?:string}>,environment:Readonly<Record<string,string|undefined>>):boolean{
 const variants:readonly Readonly<{variant:string;renderer?:string;profile?:string;retained?:boolean}>[]=schema.definitions.Policy.const.independentVariants;
 return preparedSerialCompilerGrowthV1(request,environment)&&variants.some(row=>row.variant===request.variant&&(row.renderer===undefined||row.renderer===request.renderer)&&(row.profile===undefined||row.profile===request.profile)&&(!("retained" in row)||row.retained!==true||/^[a-f0-9]{64}$/u.test(request.sourceCutDigest??"")));
}
