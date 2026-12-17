#[cfg(test)]
mod input_stamp_tests {
    use super::*;

    #[test]
    fn candidate_json_rejects_replaced_input_owners() {
        let identity = SceneIdentity { instance: 1, base: 2, generation: 3, revision: [4; 32] };
        let mut plan = DocumentScenePlan::default();
        let first = Vec::<RasterText>::with_capacity(1);
        let second = Vec::<RasterText>::with_capacity(1);
        let frame = SceneFrame::new(4.0, 5.0);
        let replacement = SceneFrame::new(4.0, 5.0);
        let mut candidate = CandidateJson::new(identity, 9, &plan, false);
        candidate.input = Some(InputStamp::new(&plan, &first, Some(&frame)));
        assert!(candidate.inputs_match(&plan, &first, Some(&frame)));
        assert!(!candidate.inputs_match(&plan, &second, Some(&frame)));
        assert!(!candidate.inputs_match(&plan, &first, Some(&replacement)));
        assert!(!candidate.inputs_match(&plan, &first, None));
        plan.nodes.reserve_exact(1);
        assert!(!candidate.inputs_match(&plan, &first, Some(&frame)));
    }
}
