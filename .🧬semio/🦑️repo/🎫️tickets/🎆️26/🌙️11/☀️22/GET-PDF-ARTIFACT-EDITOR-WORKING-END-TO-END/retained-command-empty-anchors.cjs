const f=require("fs"),t=process.argv[2];const p=t+"/🧵️retained-command-job/🦀️.rs",o=t+"/🧯️raw-allocation-close-oracle/🦀️.rs",r=t+"/🦀️.rs";const source=f.readFileSync(p,"utf8"),fixture=f.readFileSync(o,"utf8"),root=f.readFileSync(r,"utf8");const a=source.indexOf("        Self {\n            source_binding:None,",source.indexOf("    pub fn from_payload(")),b=source.indexOf("\n    fn claim_source(",a);if(a<0||b<0)throw Error("Missing retained job constructor");const current=source.slice(a,b);const start=fixture.indexOf("    ArtifactRetainedCommandJob {"),end=fixture.indexOf("\n}\n",start);if(start<0||end<0||!fixture.slice(start,end).includes("phase: ArtifactRetainedCommandPhase::Complete"))throw Error("Missing fixture literal");const replacements = [
  ["original_command_admitted,", "original_command_admitted: false,"],
  ["command: Some(payload.command),", "command: None,"],
  ["snapshot: Some(payload.snapshot),", "snapshot: None,"],
  ["snapshot_read: std::cell::RefCell::new(Some(payload.snapshot_read)),", "snapshot_read: std::cell::RefCell::new(None),"],
  ["config: Some(payload.config),", "config: None,"],["history: Some(payload.history),", "history: None,"],
  ["interaction_state: Some(payload.interaction_state),", "interaction_state: None,"],
  ["interaction_hover: Some(payload.interaction_hover),", "interaction_hover: None,"],
  ["context: payload.context,", "context: None,"],["operation: Some(payload.operation),", "operation: None,"],
  ["completion: Some(payload.completion),", "completion: None,"],
  ["command_id: payload.command_id,", "command_id,"],
  ["maximum_raw_bytes: payload.maximum_raw_bytes,", "maximum_raw_bytes,"],
  ["maximum_work_items: payload.maximum_work_items,", "maximum_work_items,"],
  ["work: Some(payload.work),", "work: None,"],
  ["producer_controller_id:payload.producer_controller_id,", "producer_controller_id: None,"],
  ["producer_tool_id:payload.producer_tool_id,", "producer_tool_id: None,"],
  ["producer_payload_schema_id:payload.producer_payload_schema_id,", "producer_payload_schema_id: None,"],
  ["producer_window_config:payload.producer_window_config,", "producer_window_config: None,"],
  ["producer_instance_operation_owner:payload.producer_instance_operation_owner,", "producer_instance_operation_owner: None,"],
  ["producer_output_chunks:payload.producer_output_chunks,", "producer_output_chunks: None,"],
  ["checkpoint_input,", "checkpoint_input: None,"],["raw_input,", "raw_input: None,"],["raw,", "raw: Vec::new(),"],
  ["admission_refusal,", "admission_refusal: None,"],
  ["phase,", "phase: ArtifactRetainedCommandPhase::Complete,"],
  ["checkpoint_interval: payload.contract.checkpoint_every_steps.max(1),", "checkpoint_interval: 1,"],
  ["progress_interval: payload.contract.progress_every_steps.max(1),", "progress_interval: 1,"],
];
const lines=current.split("\n");let inactive=current;for(const [before,after] of replacements){const key="            "+before;if(inactive.split(key).length!==2)throw Error("Constructor changed: "+before);inactive=inactive.replace(key,"            "+after);}
const given = new Set(replacements.map(([before])=>"            "+before));for(const line of given)if(!lines.includes(line))throw Error("Missing exact field: "+line);
const active=lines.filter(line=>given.has(line)&&!["            command_id: payload.command_id,","            maximum_raw_bytes: payload.maximum_raw_bytes,","            maximum_work_items: payload.maximum_work_items,"].includes(line));
const next="        Self {\n"+active.join("\n")+"\n            ..Self::empty(payload.command_id, payload.maximum_raw_bytes, payload.maximum_work_items)\n        }\n    }\n\n    pub(super) fn empty(command_id: fn(&A::Command) -> &'static str, maximum_raw_bytes: usize, maximum_work_items: usize) -> Self {\n"+inactive;
const remove='#\x5bcfg(any(test, feature = "artifact-app-testing"))]\nuse retained_command_job::ArtifactRetainedCommandPhase;\n';if(root.split(remove).length!==2)throw Error("Phase import changed");const output=[[p,source.slice(0,a)+next+source.slice(b)],[o,fixture.slice(0,start)+'    let mut job = ArtifactRetainedCommandJob::empty(|_| "fixture", raw.capacity(), 1);\n    job.raw = raw;\n    job'+fixture.slice(end)],[r,root.replace(remove,"")]];for(const [file,content] of output){if(process.argv[3]==="--apply")f.writeFileSync(file,content);console.log(file.split("/").slice(-2).join("/"),content.length);} 