/** 🧾 Produces a detached schema candidate; never writes product files. */
export function stage(text) {
  const pointer = '"properties": {"cause": {"$ref": "#/definitions/Refusal"}, "count": {"type": "integer", "minimum": 1}}';
  const replacement = pointer.replace('#/definitions/Refusal', '#/definitions/FleetObservedRefusal');
  const definition = '    "Refusal": {';
  if (text.split(pointer).length !== 3 || text.split(definition).length !== 2 || text.includes('"FleetObservedRefusal"')) {
    throw Error("Fleet refusal schema anchors changed");
  }
  return text.replaceAll(pointer, replacement).replace(definition,
    '    "FleetObservedRefusal": {\n      "description": "A diagnostic refusal cause observed in fleet load counts, without changing worker admission.",\n      "anyOf": [{"$ref": "#/definitions/Refusal"}, {"const": "implementation-behind"}]\n    },\n' + definition);
}

/** 🏷️ Stages only the diagnostic observation type and status projection types. */
export function stageTypes(core, status) {
  const match=core.match(/export type RemoteExecutionRefusalV1=[^;]+;/g);
  const marker='type RemoteExecutionDemandReportV1} from "../🟦️.ts";';
  const cause='cause:string;count:number';
  if (!match || match.length!==1 || core.includes('RemoteExecutionFleetObservedRefusalV1') ||
      status.split(marker).length!==2 || status.split(cause).length!==3 ||
      status.includes('RemoteExecutionFleetObservedRefusalV1')) throw Error("Fleet diagnostic type anchors changed");
  return {
    core:core.replace(match[0],match[0]+'\n\n/** 📊️ Refusal causes reported by fleet-load diagnostic counters. */\nexport type RemoteExecutionFleetObservedRefusalV1=RemoteExecutionRefusalV1|"attaches"|"implementation-behind";'),
    status:status.replace(marker,'type RemoteExecutionDemandReportV1,type RemoteExecutionFleetObservedRefusalV1} from "../🟦️.ts";')
      .replaceAll(cause,'cause:RemoteExecutionFleetObservedRefusalV1;count:number'),
  };
}
