
#[test]
fn independent_emission_turns_require_same_source_and_original_sheet() {
    let source = real_source::OriginalSourceTurnIssuer::new();
    let foreign = real_source::OriginalSourceTurnIssuer::new();
    let issuer = 0;
    let snapshot = fixture_snapshot();
    let other = fixture_snapshot();
    let original = OriginalReservedSnapshot { snapshot: &snapshot, current: true };
    let stale = OriginalReservedSnapshot { snapshot: &other, current: true };
    let packet = action_packet::PacketRoute(1);
    let placed = worksheet_placement::ScopedWorksheetPlacement { snapshot: &snapshot, packet: &packet };
    let mut batch = None;
    let birth = source.issue().unwrap().identity();
    WorksheetMutationEmission::receive(&original, &placed, 1, &mut batch, &mut emission_fx(&issuer, birth, 1)).result.unwrap();
    let mut donor = Some(Mutation::SetCell(SetCell {
        address: address(), value: XlsxCellValue::Number(42.0), node: None,
    }));
    for (read, turn) in [(&original, foreign.issue().unwrap().identity()), (&stale, source.issue().unwrap().identity())] {
        let denial = batch.as_mut().unwrap().append(read, &mut donor, &mut emission_fx(&issuer, turn, 1));
        assert!(denial.result.is_err());
        assert_eq!(denial.work, 0);
        assert!(donor.is_some());
    }
    for _ in 0..3 {
        let next = source.issue().unwrap().identity();
        assert_ne!(next, birth);
        let step = batch.as_mut().unwrap().append(&original, &mut donor, &mut emission_fx(&issuer, next, 1));
        assert_eq!(step.work, 1);
        step.result.unwrap();
    }
    assert!(donor.is_none());
    batch.as_mut().unwrap().seal(&original, 1, &mut emission_fx(&issuer, source.issue().unwrap().identity(), 1)).result.unwrap();
    let mut output: Option<Emit<Mutation>> = None;
    batch.as_mut().unwrap().finish(&original, &mut output, &mut emission_fx(&issuer, source.issue().unwrap().identity(), 1)).result.unwrap();
    let mut returned = None;
    WorksheetMutationEmission::return_pages(&mut batch, &original, &mut returned, &mut emission_fx(&issuer, source.issue().unwrap().identity(), 1)).result.unwrap();
    assert!(batch.is_none() && returned.is_none());
    let pages = output.unwrap().artifact_mutation_pages.unwrap();
    let mut values = pages.into_mutations();
    let Some(Mutation::SetCell(edit)) = values.next() else { panic!("number was not emitted") };
    assert!(matches!(edit.value, XlsxCellValue::Number(42.0)));
    assert!(values.next().is_none());
}
