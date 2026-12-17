//! 👥️ Process3D's exact B-Rep and Flow composed member group.
semio_os_kernel::space_member_groups! {
    pub enum Process3dMembers, Process3dMembersOpen {
        Brep(semio_s_artifact_stdio_semio_brep_member::SemioBrepMember),
        Flow(semio_s_artifact_stdio_semio_flow_member::SemioFlowMember),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use semio_os_kernel::os_store::MemberFactory;
    #[test]
    fn process3d_members_follow_the_composed_schema() {
        let actual: Vec<_> = Process3dMembers::OPEN_DECLARATIONS.iter().map(|d| (d.kind,d.standard,d.subset,d.schema)).collect();
        assert_eq!(actual, vec![("s.stdio.semio","v1","brep","stdio.semio"),("s.stdio.semio","v1","flow","stdio.semio")]);
        let slots = <semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot as semio_framework_schema_composition::ArtifactCompositionFields>::child_slots();
        assert_eq!(slots.iter().map(|slot| (slot.name,slot.many)).collect::<Vec<_>>(),vec![("stockSolid",false),("steps",false),("toolSolids",true)]);
        assert!(slots.iter().all(|slot| matches!(slot.selection, semio_framework_schema_composition::ChildSlotSelection::ArtifactKind("s.stdio.semio"))));
    }
}
