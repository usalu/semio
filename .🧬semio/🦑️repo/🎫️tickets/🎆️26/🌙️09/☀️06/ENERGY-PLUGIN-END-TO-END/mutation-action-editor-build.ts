import {applyPatch,createTwoFilesPatch,parsePatch} from "diff";
const root="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const derive=root+"🧬️schema/🧬️mutations/✨️derive/🎯️action/🦀️.rs",editor=root+"✏️editor/🎮️commands/🦀️.rs";
const prior=parsePatch(await Bun.file(new URL("./mutation-action-split.patch",import.meta.url)).text()).find(x=>x.newFileName==="b/"+derive);if(!prior)throw Error("missing reviewed derive");
const d0=await Bun.file(derive).text(),d1=applyPatch(d0,prior,{fuzzFactor:0});if(d1===false)throw Error("derive drift");
const e0=await Bun.file(editor).text();const anchor="pub const ENERGY_MODEL_NATIVE_DESCRIPTORS: &[protocol::MutationLeafDescriptor] = <semio_s_artifact_energy_model_mutations::EnergyModelMutation as protocol::Mutation<semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot>>::DESCRIPTORS;";
if(e0.split(anchor).length!==2)throw Error("descriptor anchor changed");
const insertion=`
macro_rules! define_native_action_receivers {
 ($(($action:expr, $leaf:ty)),* $(,)?) => {
  static ENERGY_MODEL_ORIGINAL_ACTION_RECEIVERS: &[(&str, semio_s_artifact_energy_model_native_mutations_single::action::NativeActionFactory<semio_s_artifact_energy_model_mutations::EnergyModelMutation>)] = &[
   $(($action, semio_s_artifact_energy_model_native_mutations_single::action::NativeActionFactory::<semio_s_artifact_energy_model_mutations::EnergyModelMutation>::of::<$leaf>())),*
  ];
 };
}
semio_s_artifact_energy_model_mutations::energy_model_native_action_roster!(define_native_action_receivers);
#[cfg(test)]
#[test]
fn native_action_receivers_follow_canonical_descriptors() {
 assert_eq!(ENERGY_MODEL_ORIGINAL_ACTION_RECEIVERS.len(), ENERGY_MODEL_NATIVE_DESCRIPTORS.len());
 type Operation = semio_s_artifact_energy_model_mutations::EnergyModelMutation;
 for (index, ((action, _), descriptor)) in ENERGY_MODEL_ORIGINAL_ACTION_RECEIVERS.iter().zip(ENERGY_MODEL_NATIVE_DESCRIPTORS).enumerate() {
  assert_eq!(*action, descriptor.aggregate_variant);
  let (actual, kind, _) = <EnergyModelEditorCommand as original_action::EnergyOriginalCommand<Operation>>::descriptor(index).expect("descriptor");
  assert_eq!((actual,kind),(*action,descriptor.semantic_kind));
 }
 assert!(<EnergyModelEditorCommand as original_action::EnergyOriginalCommand<Operation>>::descriptor(ENERGY_MODEL_NATIVE_DESCRIPTORS.len()).is_none());
 let unknown = "__unknown_native_action__";
 assert!((0..ENERGY_MODEL_NATIVE_DESCRIPTORS.len()).all(|index| <EnergyModelEditorCommand as original_action::EnergyOriginalCommand<Operation>>::descriptor(index).is_some_and(|(action,_,_)| action != unknown)));
 assert!(args_bridge::command_from_action(unknown,None).is_err());
}
`;
let e1=e0.replace(anchor,anchor+insertion);const old="semio_s_artifact_energy_model_mutations::EnergyModelMutation::ORIGINAL_ACTION_RECEIVERS.get(index)";if(e1.split(old).length!==2)throw Error("receiver anchor changed");e1=e1.replace(old,"ENERGY_MODEL_ORIGINAL_ACTION_RECEIVERS.get(index)");
const lower=root+"🧬️schema/🧬️mutations/🧳️native-singletons/🎯️action/🧪️tests/🦀️.rs",l0=await Bun.file(lower).text();
const oldDerive="#[derive(semio_framework_value::RetireOwned,semio_s_artifact_energy_model_native_derive::EnergyNativeActions)]enum Operations{Rename(Rename)}",newDerive="#[derive(semio_framework_value::RetireOwned)]enum Operations{Rename(Rename)}";
const oldFactory='assert!(Operations::original_action_receiver(law["unknown"].as_str().unwrap()).is_none());let factory=Operations::original_action_receiver("Rename").unwrap();',newFactory="let factory=NativeActionFactory::<Operations>::of::<Rename>();";
if(l0.split(oldDerive).length!==2||l0.split(oldFactory).length!==2)throw Error("lower test anchor changed");const l1=l0.replace(oldDerive,newDerive).replace(oldFactory,newFactory);
let patch="";for(const [path,before,after] of [[derive,d0,d1],[editor,e0,e1],[lower,l0,l1]] as const)patch+=createTwoFilesPatch("a/"+path,"b/"+path,before,after);
await Bun.write(new URL("./mutation-action-editor.patch",import.meta.url),patch);console.log(`Prepared three existing source owners; editor delta ${Buffer.byteLength(e1)-Buffer.byteLength(e0)} bytes.`);
