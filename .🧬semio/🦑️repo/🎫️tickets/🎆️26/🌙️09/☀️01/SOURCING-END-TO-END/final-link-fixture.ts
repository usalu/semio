import {HOST_WARDEN_POLICY_V1,decideHostWardenV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
const host=(availableMegabytes:number)=>({totalMegabytes:16384,availableMegabytes,swapUsedMegabytes:2000,swapOutMegabytesPerSecond:300,compressedMegabytes:0,pressure:"warn",swapFreeMegabytes:null,swapVolumeFreeMegabytes:null});
const ceiling={unit:"semio_hub_sourcing_component|wasm32-wasip2",kind:"final",megabytes:4096,listed:false};
const subject=(id:string,pid:number,extra:object)=>({id,pid,kind:"local-unit",rank:20,elapsedSeconds:600,megabytes:4824,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true,capMegabytes:10240,capCritical:true,ceiling,...extra});
const make=(name:string,available:number,subjects:object[])=>{const h=host(available);const previous={level:"calm",calmTicks:0},d=JSON.parse(JSON.stringify(decideHostWardenV1(HOST_WARDEN_POLICY_V1,h as never,subjects as never,previous as never)));return{name,host:h,subjects,previous,expect:d};};
console.log(JSON.stringify([
 make("ceiling: a final link over the final ceiling of its kind and within its capacity grant (hub component 4824, grant 5307) is reported only, the grant governs, even while the host swaps",1500,[subject("p201",201,{grantMegabytes:5307})]),
 make("ceiling: the same final link without a capacity grant is cancelled for the ceiling of its kind when the host is in danger",700,[subject("p202",202,{})]),
 make("ceiling: the same final link within its capacity grant is reported for the ceiling and shed only as a danger victim, never for the ceiling of its kind",700,[subject("p203",203,{grantMegabytes:5307})]),
]));
