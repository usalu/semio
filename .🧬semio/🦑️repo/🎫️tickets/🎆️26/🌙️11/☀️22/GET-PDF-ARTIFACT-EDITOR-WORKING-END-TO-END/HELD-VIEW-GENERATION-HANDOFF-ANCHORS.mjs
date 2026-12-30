// 🧭️ Detached captured transient generation handoff; admission and retirement remain required.
import {readFile,writeFile} from 'node:fs/promises';
const changes=[
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🦀️.rs",
    "a": "pub struct AgentLanePreview<A:ArtifactApp>{\n    pub key:",
    "b": "pub struct AgentLanePreview<A:ArtifactApp>{\n    pub transient_generation: Option<u64>,\n    pub key:"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🦀️.rs",
    "a": "pub struct HeldViewLanes<A: ArtifactApp> {\n    pub ticket: u64,",
    "b": "pub struct HeldViewLanes<A: ArtifactApp> {\n    pub transient_generation: u64,\n    pub ticket: u64,"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs",
    "a": "AgentLanePreview{key:Some(key),caller:",
    "b": "AgentLanePreview{transient_generation:None,key:Some(key),caller:"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-6-x/🦀️.rs",
    "a": "AgentLanePreview{key:Some(key.clone()),caller:",
    "b": "AgentLanePreview{transient_generation:None,key:Some(key.clone()),caller:"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs",
    "a": "state.producer_request=Some(request);state.completion=Some(completion);state.config=config;",
    "b": "state.transient_generation=Some(roots.transient_generation);state.producer_request=Some(request);state.completion=Some(completion);state.config=config;"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🧷️command-routes/🦀️.rs",
    "a": "semio_plugin_decl_app::app_emission::EphemeralEmit<A>,u64)>,semio_framework_job::OriginalTurnFailure>",
    "b": "semio_plugin_decl_app::app_emission::EphemeralEmit<A>,u64,u64)>,semio_framework_job::OriginalTurnFailure>"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🧷️command-routes/🦀️.rs",
    "a": "Some((emit,ephemeral,state.steps))",
    "b": "Some((emit,ephemeral,state.steps,transient_generation))"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs",
    "a": "let Some((mut emit,ephemeral,job_steps))=self.tools.advance_agent_lane_preview(action_id, cx)?",
    "b": "let Some((mut emit,ephemeral,job_steps,transient_generation))=self.tools.advance_agent_lane_preview(action_id, cx)?"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs",
    "a": "let held = semio_plugin_job::HeldViewLanes::<A> {\n            ticket:",
    "b": "let held = semio_plugin_job::HeldViewLanes::<A> {\n            transient_generation,\n            ticket:"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🧷️command-routes/🦀️.rs",
    "a": "        state.key.take();\n        let state=self.agent_lane_preview.take()",
    "b": "        let transient_generation=state.transient_generation.ok_or_else(||plugin_sdk_fault(\"completed preview lost its captured transient generation\"))?;\n        state.key.take();\n        let state=self.agent_lane_preview.take()"
  }
];
const updates=new Map();
for(const {f,a,b} of changes){const source=updates.get(f)??await readFile(f,'utf8');if(source.split(a).length!==2)throw Error('preview generation anchor not unique: '+f+' '+a);updates.set(f,source.replace(a,b))}
if(process.argv.includes('--apply'))for(const [f,s] of updates)await writeFile(f,s);else console.log('validated '+changes.length+' preview generation anchors');
