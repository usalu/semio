import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🚪️ Selects the isolated owner of a generated-input stage. */
export function playgroundGeneratedScanV1(value:Readonly<{stage:unknown;scan?:unknown}>):"react"|"all"|null{
 const {stage,scopedScan,fullScan}=schema.$defs.Route.const;
 if(value.stage!==stage)return null;
 return value.scan===scopedScan?scopedScan:fullScan;
}
