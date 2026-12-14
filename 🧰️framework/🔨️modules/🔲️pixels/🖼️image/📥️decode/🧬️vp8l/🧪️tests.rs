    use super::*;
    use semio_framework_value::{retained_clone::AuthoringWallet, RetainedCloneGrant};

    #[test]
    fn header_paid_progress_refusal_and_cancellation() {
        let source = [0x2f, 0x01, 0x80, 0x00, 0x10];
        let stock = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: size_of::<Vp8lHeaderCursor<'_>>(), maximum_depth: 1, ..Default::default() };
        let mut wallet = AuthoringWallet::new(stock, 128);
        let turn = wallet.run(stock, 1, |effect| Vp8lHeaderCursor::admit(&source, 100, false, effect)).unwrap().unwrap();
        let (mut cursor, _) = turn.output.unwrap().unwrap().unwrap();
        let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock };
        let turn = wallet.run(denied, 2, |effect| cursor.advance(false, effect)).unwrap().unwrap();
        assert!(turn.output.unwrap().unwrap().is_none());
        assert_eq!(cursor.position_bits(), 0);
        let turn = wallet.run(stock, 2, |effect| cursor.advance(true, effect)).unwrap().unwrap();
        assert_eq!(turn.output.unwrap().err(), Some(Vp8lHeaderError::Cancelled));
        assert_eq!(cursor.position_bits(), 0);
        for _ in 0..40 {
            let turn = wallet.run(stock, 2, |effect| cursor.advance(false, effect)).unwrap().unwrap();
            assert_eq!(turn.performed, 2);
            let step = turn.output.unwrap().unwrap().unwrap();
            assert_eq!(step.progress.copied_items, 1);
        }
        assert_eq!(cursor.outcome(), Some(Ok(Vp8lHeader { width: 2, height: 3, alpha_hint: true })));
    }
