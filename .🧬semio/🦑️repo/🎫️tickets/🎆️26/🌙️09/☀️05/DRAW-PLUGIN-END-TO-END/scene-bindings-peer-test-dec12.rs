#[cfg(test)]
mod peer_binding_tests {
    use super::*;

    #[test]
    fn refuses_changed_raster_roster_and_plan_storage() {
        let id = SceneIdentity { instance: 1, base: 2, generation: 3, revision: [4;32] };
        let mut plan = DocumentScenePlan::default();
        let images = Vec::<RasterText>::with_capacity(1);
        let other = Vec::<RasterText>::with_capacity(1);
        let grant = RetainedCloneGrant { maximum_items: 10, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 10 };
        let (mut owner, _) = SceneBindings::admit(id, 9, &plan, &images, Vec::new(), grant).ok().unwrap();
        assert!(owner.step(id, 9, &plan, &other, grant).result.is_err());
        assert!(owner.step(id, 9, &plan, &images, grant).result.is_ok());
        assert!(owner.take(id, 9, &plan, &other, grant).is_none());
        plan.nodes.reserve_exact(1);
        assert!(owner.take(id, 9, &plan, &images, grant).is_none());
    }
}
