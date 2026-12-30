    let mut pending = String::new();
    let previous = text(Grid3dFillPayload { done: true, decided: 1, ..Default::default() });
    let mut active = previous.clone();
    let mut activated = false;
    for row in cases["delivery"].as_array().expect("delivery sequence") {
        let n = |key: &str| row[key].as_u64().expect("number") as usize;
        let incoming = part(n("part") as u32, n("first"), n("count"));
        let phase = match admit_completed_part(&pending, &text(incoming), codes.len()) {
            Some(FillCompletion::Staged(joined)) => {
                pending = joined;
                "staged"
            }
            Some(FillCompletion::Ready(joined)) => {
                pending.clear();
                active = joined;
                "ready"
            }
            None => "ignored",
        };
        assert_eq!(Some(phase), row["phase"].as_str());
        activated |= phase == "ready";
        if activated {
            let joined = Grid3dFillPayload::decode(active.as_bytes()).expect("complete");
            assert_eq!((joined.first, joined.count, joined.part, joined.parts, joined.cells), (0, 9, 0, 0, pack_codes(codes, code_width(tiles.len()))));
        } else {
            assert_eq!(active, previous);
        }
    }
    assert_ne!(active, previous);
    assert!(pending.is_empty());
