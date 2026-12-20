//! 🫧️ Ephemeral capability arm and pointer position in the addressed Workpiece window: the pointer move and the capability arm publish as one single-unit `EphemeralWrite`, every other placement tool through the window transient lane.

use super::*;
use semio_plugin::retained_command::ArtifactCommandInputs;

#[derive(Clone, Debug, Default, PartialEq, semio_plugin::ToValue, semio_plugin::FromValue)]
#[value(rename_all = "camelCase")]
/// 🗜️ Owns the fixture evidence published by the bounded placement diff.
pub struct PlacementFixtures {
    counterbore_fixture: Option<[[[f64;3];2];2]>,
    counterbore_member: Option<String>,
    counterbore_signature: Option<String>,
    mortiser_fixture: Option<[[[f64;3];2];3]>,
    mortiser_member: Option<String>,
    mortiser_signature: Option<String>,
    nail_fixture: Option<[[[f64;3];2];2]>,
    nail_board: Option<String>,
    nail_backing: Option<String>,
    nail_signature: Option<String>,
    rotary_fixture: Option<[[[f64;3];2];2]>,
    rotary_member: Option<String>,
    rotary_signature: Option<String>,
    screw_gun_fixture: Option<[[[f64;3];2];2]>,
    screw_gun_member: Option<String>,
    screw_gun_signature: Option<String>,
    diamond_power_fixture: Option<[[[f64;3];2];2]>,
    spray_member: Option<String>,
    spray_signature: Option<String>,
    floor_saw_supports: Option<[[[f64;2];2];2]>,
    cnc_fixture: Option<semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure>,
    cnc_member: Option<String>,
    cnc_signature: Option<String>,
    floor_saw_member: Option<String>,
    floor_saw_signature: Option<String>,
    grinder_member: Option<String>,
    grinder_signature: Option<String>,
    diamond_power_member: Option<String>,
    diamond_power_signature: Option<String>,
    wall_saw_fixture: Option<semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure>,
    wall_saw_member: Option<String>,
    wall_saw_signature: Option<String>,
    palletizer_measure: Option<semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure>,
    palletizer_source: Option<String>,
    palletizer_revision: Option<String>,
    orbital_hold: Option<semio_s_artifact_process_process3d_model::snapshot::AssumedVacuumHold>,
    orbital_member: Option<String>,
}
semio_framework_value::artifact_retire_struct!(PlacementFixtures { counterbore_fixture, counterbore_member, counterbore_signature, mortiser_fixture, mortiser_member, mortiser_signature, nail_fixture, nail_board, nail_backing, nail_signature, rotary_fixture, rotary_member, rotary_signature, screw_gun_fixture, screw_gun_member, screw_gun_signature, diamond_power_fixture, spray_member, spray_signature, floor_saw_supports, cnc_fixture, cnc_member, cnc_signature, floor_saw_member, floor_saw_signature, grinder_member, grinder_signature, diamond_power_member, diamond_power_signature, wall_saw_fixture, wall_saw_member, wall_saw_signature, palletizer_measure, palletizer_source, palletizer_revision, orbital_hold, orbital_member });

#[derive(Clone, Debug, Default, PartialEq, semio_plugin::ToValue, semio_plugin::FromValue)]
#[value(rename_all = "camelCase")]
pub struct PlacementHover {
    utility: Option<String>,
    position: Option<[f64; 3]>,
    machine_id: Option<String>,
    capability_id: Option<String>,
    anchor: Option<[f64; 3]>,
    curve_point: Option<[f64; 3]>,
    fixtures: Option<Box<PlacementFixtures>>,
}
semio_framework_value::artifact_retire_struct!(PlacementHover { utility, position, machine_id, capability_id, anchor, curve_point, fixtures });
semio_plugin::transient_root! {
    state: PlacementHover, mutation: PlacementHoverMutation, diff: PlacementHoverDiff,
    owner: "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/👆️placement",
    kind: "set-placement-hover", display_name: "Set Process3d Placement Hover",
    payload_schema: "process.3d.placementhover", envelope: "process.3d.placementhover", extension: "placementhover",
    fields: { utility: Option<String>, position: Option<[f64; 3]>, machine_id: Option<String>, capability_id: Option<String>, anchor: Option<[f64; 3]>, curve_point: Option<[f64; 3]>, fixtures: Option<Box<PlacementFixtures>>, },
}
semio_plugin::window_transient_owners! {
    state: PlacementHover, mutation: PlacementHoverMutation,
    windows: { WorkpiecePlacementOwner => workpiece::PROCESS_3D_PLAY_WINDOW_MAIN },
}

impl PlacementHover {
    pub(super) fn orbital_hold_for(&self,ids:&[String])->Option<&semio_s_artifact_process_process3d_model::snapshot::AssumedVacuumHold> {let fixtures=self.fixtures.as_deref()?;if ids.len()==1&&fixtures.orbital_member.as_deref()==ids.first().map(String::as_str){fixtures.orbital_hold.as_ref()}else{None}}
    pub(super) fn wall_saw_fixture_for(&self,ids:&[String],snapshot:&Process3dSnapshot,cursor:Option<usize>)->Option<&semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure> {let fixtures=self.fixtures.as_deref()?;if ids.len()!=1||fixtures.wall_saw_member.as_deref()!=ids.first().map(String::as_str){return None;}let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,ids);let (signature,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(snapshot,cursor,&input)?;if fixtures.wall_saw_signature.as_deref()!=Some(format!("{signature}:{cursor}").as_str()){return None;}fixtures.wall_saw_fixture.as_ref()}
    pub(super) fn spray_ready_for(&self,ids:&[String],snapshot:&Process3dSnapshot,cursor:Option<usize>)->bool {let Some(fixtures)=self.fixtures.as_deref() else{return false;};if ids.len()!=1||fixtures.spray_member.as_deref()!=ids.first().map(String::as_str){return false;}let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,ids);let Some((signature,cursor))=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(snapshot,cursor,&input) else{return false};let Some((machine,capability))=self.capability() else{return false};let Some((_,capability))=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability) else{return false};let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);fixtures.spray_signature.as_deref()==Some(format!("{signature}:{cursor}:{settings:?}").as_str())}
    pub(super) fn grinder_confirmed_for(&self,ids:&[String],snapshot:&Process3dSnapshot,cursor:Option<usize>)->bool {let Some(fixtures)=self.fixtures.as_deref() else{return false;};if ids.len()!=1||fixtures.grinder_member.as_deref()!=ids.first().map(String::as_str){return false;}let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,ids);let Some((signature,cursor))=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(snapshot,cursor,&input) else{return false};let Some((machine,capability))=self.capability() else{return false};let Some((_,capability))=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability) else{return false};let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);fixtures.grinder_signature.as_deref()==Some(format!("{signature}:{cursor}:{settings:?}").as_str())}
    pub(super) fn cnc_fixture_for(&self,ids:&[String],snapshot:&Process3dSnapshot,cursor:Option<usize>)->Option<&semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure> {let fixtures=self.fixtures.as_deref()?;if ids.len()!=1||fixtures.cnc_member.as_deref()!=ids.first().map(String::as_str){return None}let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,ids);let (signature,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(snapshot,cursor,&input)?;let (machine,capability)=self.capability()?;let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability)?;let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);let fixture=fixtures.cnc_fixture.as_ref()?;if fixtures.cnc_signature.as_deref()!=Some(format!("{signature}:{cursor}:{settings:?}:{fixture:?}").as_str()){return None}Some(fixture)}
    pub(super) fn floor_saw_supports_for(&self,ids:&[String],snapshot:&Process3dSnapshot,cursor:Option<usize>)->Option<&[[[f64;2];2];2]> {let fixtures=self.fixtures.as_deref()?;if ids.len()!=1||fixtures.floor_saw_member.as_deref()!=ids.first().map(String::as_str){return None}let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,ids);let (signature,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(snapshot,cursor,&input)?;let (machine,capability)=self.capability()?;let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability)?;let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);if fixtures.floor_saw_signature.as_deref()!=Some(format!("{signature}:{cursor}:{settings:?}").as_str()){return None}fixtures.floor_saw_supports.as_ref()}
    pub(super) fn counterbore_fixture_for(&self,ids:&[String],snapshot:&Process3dSnapshot,cursor:Option<usize>)->Option<&[[[f64;3];2];2]> {let fixtures=self.fixtures.as_deref()?;if ids.len()!=1||fixtures.counterbore_member.as_deref()!=ids.first().map(String::as_str){return None}let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,ids);let (signature,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(snapshot,cursor,&input)?;let (machine,capability)=self.capability()?;let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability)?;let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);if fixtures.counterbore_signature.as_deref()!=Some(format!("{signature}:{cursor}:{settings:?}").as_str()){return None}fixtures.counterbore_fixture.as_ref()}
    pub(super) fn mortiser_fixture_for(&self,ids:&[String],snapshot:&Process3dSnapshot,cursor:Option<usize>)->Option<&[[[f64;3];2];3]> {let fixtures=self.fixtures.as_deref()?;if ids.len()!=1||fixtures.mortiser_member.as_deref()!=ids.first().map(String::as_str){return None}let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,ids);let (signature,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(snapshot,cursor,&input)?;let (machine,capability)=self.capability()?;let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability)?;let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);let fixture=fixtures.mortiser_fixture.as_ref()?;if fixtures.mortiser_signature.as_deref()!=Some(format!("{signature}:{cursor}:{settings:?}:{fixture:?}").as_str()){return None}Some(fixture)}

    pub(super) fn nail_fixture_for(&self,ids:&[String],snapshot:&Process3dSnapshot,cursor:Option<usize>)->Option<(&str,&[[[f64;3];2];2])> {let fixtures=self.fixtures.as_deref()?;
      if ids.len()!=1||fixtures.nail_board.as_deref()!=ids.first().map(String::as_str){return None}
      let board=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,ids);let backing=fixtures.nail_backing.as_deref()?;
      let (a,at)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(snapshot,cursor,&board)?;
      let (b,bt)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(snapshot,cursor,backing)?;
      if at!=bt{return None}let (machine,capability)=self.capability()?;
      let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability)?;
      let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);let fixture=fixtures.nail_fixture.as_ref()?;
      if fixtures.nail_signature.as_deref()!=Some(format!("{a}:{b}:{at}:{board}:{backing}:{settings:?}:{fixture:?}:true:true").as_str()){return None}
      Some((backing,fixture))
    }

    pub(super) fn rotary_fixture_for(&self,ids:&[String],snapshot:&Process3dSnapshot,cursor:Option<usize>)->Option<&[[[f64;3];2];2]> {
      let fixtures=self.fixtures.as_deref()?;if ids.len()!=1||fixtures.rotary_member.as_deref()!=ids.first().map(String::as_str){return None}
      let source=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,ids);
      let (sig,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(snapshot,cursor,&source)?;
      let (machine,capability_id)=self.capability()?;let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability_id)?;
      let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);let fixture=fixtures.rotary_fixture.as_ref()?;
      if fixtures.rotary_signature.as_deref()!=Some(format!("{sig}:{cursor}:{source}:{machine}:{capability_id}:{settings:?}:{fixture:?}:true").as_str()){return None}Some(fixture)
    }
    pub(super) fn screw_gun_fixture_for(&self,ids:&[String],snapshot:&Process3dSnapshot,cursor:Option<usize>)->Option<&[[[f64;3];2];2]> {let fixtures=self.fixtures.as_deref()?;if ids.len()!=1||fixtures.screw_gun_member.as_deref()!=ids.first().map(String::as_str){return None}let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,ids);let (signature,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(snapshot,cursor,&input)?;let (machine,capability)=self.capability()?;let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability)?;let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);let fixture=fixtures.screw_gun_fixture.as_ref()?;if fixtures.screw_gun_signature.as_deref()!=Some(format!("{signature}:{cursor}:{settings:?}:{fixture:?}").as_str()){return None}Some(fixture)}
    pub(super) fn diamond_power_fixture_for(&self,ids:&[String],snapshot:&Process3dSnapshot,cursor:Option<usize>)->Option<&[[[f64;3];2];2]> {let fixtures=self.fixtures.as_deref()?;if ids.len()!=1||fixtures.diamond_power_member.as_deref()!=ids.first().map(String::as_str){return None;}let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,ids);let (signature,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(snapshot,cursor,&input)?;if fixtures.diamond_power_signature.as_deref()!=Some(format!("{signature}:{cursor}").as_str()){return None;}fixtures.diamond_power_fixture.as_ref()}
    pub(super) fn palletizer_for(&self,ids:&[String],snapshot:&Process3dSnapshot,cursor:Option<usize>)->Option<&semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure>{let fixtures=self.fixtures.as_deref()?;if ids.len()!=1||fixtures.palletizer_source.as_deref()!=ids.first().map(String::as_str){return None}let source=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,ids);let measure=fixtures.palletizer_measure.as_ref()?;let (revision,cursor)=semio_s_artifact_process_process3d_inferences::palletizer_revision_at(snapshot,cursor,&source,measure)?;if fixtures.palletizer_revision.as_deref()!=Some(format!("{:?}:{cursor}",revision).as_str()){return None}Some(measure)}
    pub(super) fn anchor(&self) -> Option<[f64; 3]> { self.anchor }
    pub(super) fn curve_point(&self) -> Option<[f64; 3]> { self.curve_point }

    pub(super) fn capability(&self) -> Option<(&str, &str)> {
        self.machine_id.as_deref().zip(self.capability_id.as_deref())
    }

    pub(super) fn position(&self, utility: &str) -> Option<[f64; 3]> {
        self.position.filter(|_| self.utility.as_deref() == Some(utility))
    }
}

/// 🎯️ A pointer hover repaints the addressed workpiece window only: its ghost and status line are the sole projections of the ephemeral placement state, so panels, catalogues, engagements and measures stay untouched.
fn hover_ui_scope() -> semio_plugin::kernel::UiDirtyScope {
    semio_plugin::kernel::UiDirtyScope::Partial { window_bodies: vec![workpiece::PROCESS_3D_PLAY_BODY_MAIN.into()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false }
}

type App = EditorApp<Process3dPlayApp>;
pub(super) struct PlacementWork(pub BoundedArtifactCommandWork<App>);
impl ArtifactCommandWork<App> for PlacementWork {
    fn tool_id(&self) -> &'static str { self.0.tool_id() }
    fn extent(&self, command: &Process3dCommand, snapshot: &Process3dSnapshot, interaction: &protocol::InteractionState, context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>) -> Option<usize> {
        self.0.extent(command, snapshot, interaction, context)
    }
    fn work_demands(&self, input: &ArtifactCommandInputs<'_, App>, maximum: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        self.0.work_demands(input, maximum)
    }
    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(std::mem::size_of::<Self>()) }
    fn reports_progress(&self) -> bool { false }
    fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, semio_framework_job::OriginalTurnFailure> {
        let outcome = self.0.step(input, cx)?;
        let ArtifactCommandWorkStep::Complete(mut emit) = outcome else { return Ok(outcome); };
        if matches!(input.command, Process3dCommand::WorldPointerMove(_)) && emit.effects.is_empty() && emit.artifact_mutations.is_empty() && emit.config_mutations.is_empty() {
            emit.ui_scope = hover_ui_scope();
        }
        let Some(context) = input.context else { return Ok(ArtifactCommandWorkStep::Complete(emit)); };
        let Some(view) = context.view_state.as_deref() else { return Ok(ArtifactCommandWorkStep::Complete(emit)); };
        let from_panel = matches!(input.command, Process3dCommand::PlaceCapability(_) | Process3dCommand::ArmOrbitalSand(_) | Process3dCommand::ArmWallSawPanel(_) | Process3dCommand::ArmAngleGrinderParting(_) | Process3dCommand::ArmPillarCounterbore(_) | Process3dCommand::ArmHollowChiselMortise(_) | Process3dCommand::ArmNailGunContact(_) | Process3dCommand::ArmRotaryHammerAnchorBore(_) | Process3dCommand::ArmScrewGunDrive(_) | Process3dCommand::ArmCncRouterSlotRoute(_) | Process3dCommand::ArmDiamondPowerCrosscut(_) | Process3dCommand::ArmPalletizeLayer(_));
        let Some(window_id) = workpiece::placement_window_id(view, from_panel) else { return Ok(ArtifactCommandWorkStep::Complete(emit)); };
        let utility = view.active_utility_id.as_deref().unwrap_or(PROCESS3D_DEFAULT_UTILITY);
        let previous = from_snapshot(context.window_transient.as_ref());
        let chosen_utility = workpiece::placement::PLACE_CAPABILITY_UTILITY;
        let next = match input.command {
            Process3dCommand::ArmOrbitalSand(target) => {
                let armed=emit.effects.iter().any(|effect|matches!(effect,semio_plugin::Effect::SetActiveUtility {utility_id,window_id:addressed} if utility_id==chosen_utility && addressed==window_id))||(utility==chosen_utility&&previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())));
                let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();
                if !armed||ids.len()!=1{return Ok(ArtifactCommandWorkStep::Complete(Default::default()));}
                PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),fixtures:Some(Box::new(PlacementFixtures{orbital_hold:Some(target.hold.clone()),orbital_member:Some(ids[0].clone()),..Default::default()})),..Default::default()}
            }
            Process3dCommand::ArmWallSawPanel(target) => {
                let armed=emit.effects.iter().any(|effect|matches!(effect,semio_plugin::Effect::SetActiveUtility {utility_id,window_id:addressed} if utility_id==chosen_utility && addressed==window_id))||(utility==chosen_utility&&previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())));
                let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();
                if !armed||ids.len()!=1{return Ok(ArtifactCommandWorkStep::Complete(Default::default()));}
                let selected=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot,ids);let Some((signature,cursor))=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&selected) else{return Ok(ArtifactCommandWorkStep::Complete(Default::default()));};
                PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),fixtures:Some(Box::new(PlacementFixtures{wall_saw_fixture:Some(target.measure.clone()),wall_saw_member:Some(ids[0].clone()),wall_saw_signature:Some(format!("{signature}:{cursor}")),..Default::default()})),..Default::default()}
            }
            Process3dCommand::ArmCuringCompoundSpray(target) => {
                let selected=(|| {
                    if !target.surface_ready{return None;}
                    let armed=emit.effects.iter().any(|effect|matches!(effect,semio_plugin::Effect::SetActiveUtility {utility_id,window_id:addressed} if utility_id==chosen_utility && addressed==window_id))||(utility==chosen_utility&&previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())));
                    let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();
                    if !armed||ids.len()!=1{return None;}
                    let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop,&target.machine_id,&target.capability_id)?;
                    if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::CuringCompoundSpray{..}){return None;}
                    let selected=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot,ids);
                    let (signature,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&selected)?;
                    Some(PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),fixtures:Some(Box::new(PlacementFixtures{spray_member:Some(ids[0].clone()),spray_signature:Some(format!("{signature}:{cursor}:{:?}",semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None))),..Default::default()})),..Default::default()})
                })();
                selected.unwrap_or_else(||{let mut cleared=previous.clone();cleared.fixtures=None;cleared})
            }
            Process3dCommand::ArmAngleGrinderParting(target) => {
                if !target.clamp_confirmed {
                    let mut cleared=previous.clone();
                    if previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())) {cleared.fixtures=None;}
                    cleared
                } else {
                let armed=emit.effects.iter().any(|effect|matches!(effect,semio_plugin::Effect::SetActiveUtility {utility_id,window_id:addressed} if utility_id==chosen_utility && addressed==window_id))||(utility==chosen_utility&&previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())));
                let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();
                if !armed||ids.len()!=1{return Ok(ArtifactCommandWorkStep::Complete(Default::default()));}
                let Some((_,capability))=semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop,&target.machine_id,&target.capability_id) else{return Ok(ArtifactCommandWorkStep::Complete(Default::default()));};if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::AngleGrinderParting{..}){return Ok(ArtifactCommandWorkStep::Complete(Default::default()));}let selected=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot,ids);let Some((signature,cursor))=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&selected) else{return Ok(ArtifactCommandWorkStep::Complete(Default::default()));};
                PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),fixtures:Some(Box::new(PlacementFixtures{grinder_member:Some(ids[0].clone()),grinder_signature:Some(format!("{signature}:{cursor}:{:?}",semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None))),..Default::default()})),..Default::default()}
                }
            }
            Process3dCommand::ArmPillarCounterbore(target) => {
                if !target.fixture.iter().all(|[a,b]|(0..3).all(|i|a[i].is_finite()&&b[i].is_finite()&&a[i]<b[i])) {
                    let mut cleared=previous.clone();if previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())) {cleared.fixtures=None;}cleared
                } else {
                let armed=emit.effects.iter().any(|effect|matches!(effect,semio_plugin::Effect::SetActiveUtility {utility_id,window_id:addressed} if utility_id==chosen_utility && addressed==window_id))||(utility==chosen_utility&&previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())));
                let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();
                if !armed||ids.len()!=1{return Ok(ArtifactCommandWorkStep::Complete(Default::default()));}
                let Some((_,capability))=semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop,&target.machine_id,&target.capability_id) else{return Ok(ArtifactCommandWorkStep::Complete(Default::default()));};if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PillarCounterbore{..}){return Ok(ArtifactCommandWorkStep::Complete(Default::default()));}
                let selected=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot,ids);let Some((signature,cursor))=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&selected) else{return Ok(ArtifactCommandWorkStep::Complete(Default::default()));};
                PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),fixtures:Some(Box::new(PlacementFixtures{counterbore_fixture:Some(target.fixture),counterbore_member:Some(ids[0].clone()),counterbore_signature:Some(format!("{signature}:{cursor}:{:?}",semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None))),..Default::default()})),..Default::default()}
                }
            }
            Process3dCommand::ArmHollowChiselMortise(target) => {
                if !target.fixture.iter().all(|[a,b]|(0..3).all(|i|a[i].is_finite()&&b[i].is_finite()&&a[i]<b[i])) {
                    let mut cleared=previous.clone();if previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())) {cleared.fixtures=None;}cleared
                } else {
                let armed=emit.effects.iter().any(|effect|matches!(effect,semio_plugin::Effect::SetActiveUtility {utility_id,window_id:addressed} if utility_id==chosen_utility && addressed==window_id))||(utility==chosen_utility&&previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())));
                let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();
                if !armed||ids.len()!=1{return Ok(ArtifactCommandWorkStep::Complete(Default::default()));}
                let Some((_,capability))=semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop,&target.machine_id,&target.capability_id) else{return Ok(ArtifactCommandWorkStep::Complete(Default::default()));};if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::HollowChiselMortise{..}){return Ok(ArtifactCommandWorkStep::Complete(Default::default()));}
                let selected=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot,ids);let Some((signature,cursor))=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&selected) else{return Ok(ArtifactCommandWorkStep::Complete(Default::default()));};
                PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),fixtures:Some(Box::new(PlacementFixtures{mortiser_fixture:Some(target.fixture),mortiser_member:Some(ids[0].clone()),mortiser_signature:Some(format!("{signature}:{cursor}:{:?}:{:?}",semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None),target.fixture)),..Default::default()})),..Default::default()}
                }
            }
            Process3dCommand::ArmCncRouterSlotRoute(target) => {
                let selected=(||{if !target.vacuum_confirmed||!(0..3).all(|i|target.bed_min[i].is_finite()&&target.bed_max[i].is_finite()&&target.bed_min[i]<target.bed_max[i])||![target.cup_one,target.cup_two,target.cup_three].iter().flatten().all(|n|n.is_finite()){return None}let armed=emit.effects.iter().any(|effect|matches!(effect,semio_plugin::Effect::SetActiveUtility {utility_id,window_id:addressed} if utility_id==chosen_utility&&addressed==window_id))||(utility==chosen_utility&&previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())));let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();if !armed||ids.len()!=1{return None}let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop,&target.machine_id,&target.capability_id)?;if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::CncRouterSlotRoute{..}){return None}let selected=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot,ids);let (signature,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&selected)?;let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);let mut fixture=settings.clone();let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CncRouterSlotRoute{bed_min,bed_max,cup_one,cup_two,cup_three,vacuum_confirmed,..}=&mut fixture else{return None};(*bed_min,*bed_max,*cup_one,*cup_two,*cup_three,*vacuum_confirmed)=(target.bed_min,target.bed_max,target.cup_one,target.cup_two,target.cup_three,true);Some(PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),fixtures:Some(Box::new(PlacementFixtures{cnc_member:Some(ids[0].clone()),cnc_signature:Some(format!("{signature}:{cursor}:{settings:?}:{fixture:?}")),cnc_fixture:Some(fixture),..Default::default()})),..Default::default()})})();selected.unwrap_or_else(||{let mut cleared=previous.clone();cleared.fixtures=None;cleared})
            }
            Process3dCommand::ArmFloorSawCrosscut(target) => {
                let selected=(||{if !target.supports.iter().all(|[a,b]|(0..2).all(|i|a[i].is_finite()&&b[i].is_finite()&&a[i]<b[i])){return None}let armed=emit.effects.iter().any(|effect|matches!(effect,semio_plugin::Effect::SetActiveUtility {utility_id,window_id:addressed} if utility_id==chosen_utility&&addressed==window_id))||(utility==chosen_utility&&previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())));let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();if !armed||ids.len()!=1{return None}let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop,&target.machine_id,&target.capability_id)?;if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::FloorSawCrosscut{..}){return None}let selected=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot,ids);let (signature,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&selected)?;Some(PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),fixtures:Some(Box::new(PlacementFixtures{floor_saw_supports:Some(target.supports),floor_saw_member:Some(ids[0].clone()),floor_saw_signature:Some(format!("{signature}:{cursor}:{:?}",semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None))),..Default::default()})),..Default::default()})})();selected.unwrap_or_else(||{let mut cleared=previous.clone();cleared.fixtures=None;cleared})
            }

            Process3dCommand::ArmNailGunContact(target) => {
                let candidate=(|| {
                    if !target.contact_depressed||!target.trigger_intent||target.backing_input.is_empty()||
                        !target.fixture.iter().all(|[a,b]|(0..3).all(|i|a[i].is_finite()&&b[i].is_finite()&&a[i]<b[i])) {return None}
                    let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();
                    if ids.len()!=1{return None}
                    let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop,&target.machine_id,&target.capability_id)?;
                    if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::NailGunContact{..}){return None}
                    let board=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot,ids);
                    if board==target.backing_input{return None}
                    let (a,at)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&board)?;
                    let (b,bt)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&target.backing_input)?;
                    if at!=bt{return None}
                    let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);
                    Some(PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),fixtures:Some(Box::new(PlacementFixtures{nail_fixture:Some(target.fixture),nail_board:Some(ids[0].clone()),nail_backing:Some(target.backing_input.clone()),nail_signature:Some(format!("{a}:{b}:{at}:{board}:{}:{settings:?}:{:?}:true:true",target.backing_input,target.fixture)),..Default::default()})),..Default::default()})
                })();
                candidate.unwrap_or_else(||{let mut cleared=previous.clone();cleared.fixtures=None;cleared})
            }

            Process3dCommand::ArmRotaryHammerAnchorBore(target) => {
              let candidate=(||{
                let fixture=[[target.table_min,target.table_max],[target.clamp_min,target.clamp_max]];
                if !target.dust_extraction_confirmed||!fixture.iter().all(|[a,b]|(0..3).all(|i|a[i].is_finite()&&b[i].is_finite()&&a[i]<b[i])){return None}
                let armed=emit.effects.iter().any(|effect|matches!(effect,semio_plugin::Effect::SetActiveUtility {utility_id,window_id:addressed} if utility_id==chosen_utility&&addressed==window_id))||(utility==chosen_utility&&previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())));
                let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();if !armed||ids.len()!=1{return None}
                let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop,&target.machine_id,&target.capability_id)?;
                if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RotaryHammerAnchorBore{..}){return None}
                let source=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot,ids);
                let (sig,cursor)=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&source)?;
                let settings=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None);
                Some(PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),fixtures:Some(Box::new(PlacementFixtures{rotary_fixture:Some(fixture),rotary_member:Some(ids[0].clone()),rotary_signature:Some(format!("{sig}:{cursor}:{source}:{}:{}:{settings:?}:{fixture:?}:true",target.machine_id,target.capability_id)),..Default::default()})),..Default::default()})
              })();
              candidate.unwrap_or_else(||{let mut cleared=previous.clone();cleared.fixtures=None;cleared})
            }
            Process3dCommand::ArmScrewGunDrive(target) => {
                if !target.fixture.iter().all(|[a,b]|(0..3).all(|i|a[i].is_finite()&&b[i].is_finite()&&a[i]<b[i])) {
                    let mut cleared=previous.clone();if previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())) {cleared.fixtures=None;}cleared
                } else {
                let armed=emit.effects.iter().any(|effect|matches!(effect,semio_plugin::Effect::SetActiveUtility {utility_id,window_id:addressed} if utility_id==chosen_utility && addressed==window_id))||(utility==chosen_utility&&previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())));
                let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();
                if !armed||ids.len()!=1{return Ok(ArtifactCommandWorkStep::Complete(Default::default()));}
                let Some((_,capability))=semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop,&target.machine_id,&target.capability_id) else{return Ok(ArtifactCommandWorkStep::Complete(Default::default()));};if !matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ScrewGunDrive{..}){return Ok(ArtifactCommandWorkStep::Complete(Default::default()));}
                let selected=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot,ids);let Some((signature,cursor))=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&selected) else{return Ok(ArtifactCommandWorkStep::Complete(Default::default()));};
                PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),fixtures:Some(Box::new(PlacementFixtures{screw_gun_fixture:Some(target.fixture),screw_gun_member:Some(ids[0].clone()),screw_gun_signature:Some(format!("{signature}:{cursor}:{:?}:{:?}",semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,None),target.fixture)),..Default::default()})),..Default::default()}
                }
            }
            Process3dCommand::ArmDiamondPowerCrosscut(target) => {
                let armed=emit.effects.iter().any(|effect|matches!(effect,semio_plugin::Effect::SetActiveUtility {utility_id,window_id:addressed} if utility_id==chosen_utility && addressed==window_id))||(utility==chosen_utility&&previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())));
                let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();
                if !armed||ids.len()!=1{return Ok(ArtifactCommandWorkStep::Complete(Default::default()));}
                let selected=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot,ids);let Some((signature,cursor))=semio_s_artifact_process_process3d_inferences::wall_saw_panel_source_signature(input.snapshot,input.config.resolved_up_to,&selected) else{return Ok(ArtifactCommandWorkStep::Complete(Default::default()));};
                PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),fixtures:Some(Box::new(PlacementFixtures{diamond_power_fixture:Some(target.supports),diamond_power_member:Some(ids[0].clone()),diamond_power_signature:Some(format!("{signature}:{cursor}")),..Default::default()})),..Default::default()}
            }
            Process3dCommand::ArmPalletizeLayer(target)=>{let armed=emit.effects.iter().any(|effect|matches!(effect,semio_plugin::Effect::SetActiveUtility{utility_id,window_id:addressed} if utility_id==chosen_utility&&addressed==window_id))||(utility==chosen_utility&&previous.capability()==Some((target.machine_id.as_str(),target.capability_id.as_str())));let ids=input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or_default();if !armed||ids.len()!=1{return Ok(ArtifactCommandWorkStep::Complete(Default::default()))}let source=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot,ids);let Some((revision,cursor))=semio_s_artifact_process_process3d_inferences::palletizer_revision_at(input.snapshot,input.config.resolved_up_to,&source,&target.measure) else{return Ok(ArtifactCommandWorkStep::Complete(Default::default()))};PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),fixtures:Some(Box::new(PlacementFixtures{palletizer_measure:Some(target.measure.clone()),palletizer_source:Some(ids[0].clone()),palletizer_revision:Some(format!("{:?}:{cursor}",revision)),..Default::default()})),..Default::default()}}
            Process3dCommand::PlaceCapability(target) => {
                let armed = emit.effects.iter().any(|effect| matches!(effect, semio_plugin::Effect::SetActiveUtility { utility_id, window_id: addressed } if utility_id == chosen_utility && addressed == window_id));
                if !armed || (utility == chosen_utility && previous.capability() == Some((target.machine_id.as_str(), target.capability_id.as_str()))) {
                    return Ok(ArtifactCommandWorkStep::Complete(emit));
                }
                PlacementHover { utility: Some(chosen_utility.into()), machine_id: Some(target.machine_id.clone()), capability_id: Some(target.capability_id.clone()), ..Default::default() }
            }
            Process3dCommand::WorldPointerMove(payload) if utility == chosen_utility && previous.capability().is_some() => {
                PlacementHover { position: Some(payload.position), ..previous.clone() }
            }
            Process3dCommand::WorldPointerDown(payload) if utility == chosen_utility && previous.curve_point.is_none() && previous.capability().and_then(|(m, c)| semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop, m, c)).is_some_and(|(_, c)| matches!(c.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BandSawCurve { .. })) => {
                if !payload.position.iter().all(|value| value.is_finite()) { return Ok(ArtifactCommandWorkStep::Complete(emit)); }
                if previous.anchor.is_none() {
                    let ids = input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection| selection.ids.as_slice()).unwrap_or_default();
                    let selected = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot, ids);
                    let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(input.snapshot);
                    let producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&selected).and_then(|(producer, _)| input.snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
                    let cursor = input.config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
                    let Some(point) = semio_s_artifact_process_process3d_inferences::snap_band_saw_edge_at(&scene,cursor,&selected,payload.position) else { return Ok(ArtifactCommandWorkStep::Complete(emit)); };
                    PlacementHover { anchor: Some(point), position: Some(point), ..previous.clone() }
                } else {
                    let anchor = previous.anchor.expect("anchor");
                    let tolerance = 8.0 * f32::EPSILON as f64 * anchor[2].abs().max(1.0);
                    if (payload.position[2] - anchor[2]).abs() > tolerance { return Ok(ArtifactCommandWorkStep::Complete(emit)); }
                    PlacementHover { curve_point: Some(payload.position), position: Some(payload.position), ..previous.clone() }
                }
            }
            Process3dCommand::WorldPointerDown(payload) if utility == chosen_utility && previous.anchor.is_none() && previous.capability().and_then(|(m, c)| semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop, m, c)).is_some_and(|(_, c)| matches!(c.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ThroughProfile { .. })) => {
                let Some((_, capability)) = previous.capability().and_then(|(m, c)| semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop, m, c)) else { return Ok(ArtifactCommandWorkStep::Complete(emit)); };
                let semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ThroughProfile { process, .. } = &capability.recipe else { return Ok(ArtifactCommandWorkStep::Complete(emit)); };
                let ids = input.interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN).map(|selection| selection.ids.as_slice()).unwrap_or_default();
                let selected = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(input.snapshot, ids);
                let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(input.snapshot);
                let producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&selected).and_then(|(producer, _)| input.snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
                let cursor = input.config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
                let Some(point) = semio_s_artifact_process_process3d_inferences::snap_profile_edge_at(&scene, cursor, &selected, *process, payload.position) else { return Ok(ArtifactCommandWorkStep::Complete(emit)); };
                PlacementHover { anchor: Some(point), position: Some(point), ..previous.clone() }
            }
            Process3dCommand::WorldPointerDown(payload) if utility == chosen_utility && previous.anchor.is_none() && previous.capability().and_then(|(m,c)|semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop,m,c)).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PlungeGroove { .. })) => {
                if !payload.position.iter().all(|value|value.is_finite()) {return Ok(ArtifactCommandWorkStep::Complete(emit));}
                PlacementHover {anchor:Some(payload.position),position:Some(payload.position),..previous.clone()}
            }
            Process3dCommand::WorldPointerDown(payload) if utility == chosen_utility && previous.anchor.is_none() && previous.capability().and_then(|(m, c)| semio_s_artifact_process_process3d_inferences::find_capability(&input.snapshot.workshop, m, c)).is_some_and(|(_, c)| matches!(c.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RoutedPass { .. })) => {
                let semio_s_artifact_process_process3d_model::snapshot::WorkingSolid::Box { height, .. } = &input.snapshot.stock_payload.solid else { return Ok(ArtifactCommandWorkStep::Complete(emit)); };
                let top = input.snapshot.stock_pose.position[2] + height / 2.0;
                let tolerance = 16.0 * f64::EPSILON * top.abs().max(height.abs());
                if !top.is_finite() || !payload.position.iter().all(|value| value.is_finite()) || (payload.position[2] - top).abs() > tolerance { return Ok(ArtifactCommandWorkStep::Complete(emit)); }
                PlacementHover { anchor: Some(payload.position), position: Some(payload.position), ..previous.clone() }
            }
            Process3dCommand::WorldPointerDown(_) if utility == chosen_utility && emit.artifact_mutations.is_empty() => {
                return Ok(ArtifactCommandWorkStep::Complete(emit));
            }
            _ => PlacementHover::default(),
        };
        if next == previous { return Ok(ArtifactCommandWorkStep::Complete(emit)); }
        if matches!(input.command, Process3dCommand::PlaceCapability(_) | Process3dCommand::ArmOrbitalSand(_) | Process3dCommand::ArmWallSawPanel(_) | Process3dCommand::ArmAngleGrinderParting(_) | Process3dCommand::ArmPillarCounterbore(_) | Process3dCommand::ArmHollowChiselMortise(_) | Process3dCommand::ArmNailGunContact(_) | Process3dCommand::ArmRotaryHammerAnchorBore(_) | Process3dCommand::ArmScrewGunDrive(_) | Process3dCommand::ArmCncRouterSlotRoute(_) | Process3dCommand::ArmDiamondPowerCrosscut(_) | Process3dCommand::ArmPalletizeLayer(_) | Process3dCommand::WorldPointerMove(_)) {
            let mutation = semio_plugin::WindowTransientMutation::of::<WorkpiecePlacementOwner>(window_id, PlacementHoverMutation::Snapshot { transient: next });
            emit.ephemeral_writes.push(semio_plugin::EphemeralWrite::from(mutation));
            return Ok(ArtifactCommandWorkStep::Complete(emit));
        }
        let mutation = addressed(view, next).map_err(semio_framework_job::OriginalTurnFailure::from)?;
        Ok(ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: semio_plugin::EphemeralEmit { window_transient: vec![mutation], ..Default::default() } })
    }
}
