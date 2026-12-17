
    fn export_resolved_svg(plan: DocumentScenePlan, cap: usize, funds: &mut funding::Wallet) {
        let medium = std::env::var_os("DRAW_JOINT_SVG_MEDIUM").is_some();
        let view_box = if medium { [0.0, 0.0, 416.0, 416.0] } else { [-8.0, -8.0, 40.0, 32.0] };
        let limits = crate::svg_writer::SvgWriteLimits {
            view_box, max_output_bytes: 2_000_000, max_work: 12_000_000,
        };
        if medium && cap == 512 {
            assert!(drive_svg(plan.clone(), limits, cap, funds, true).is_none());
        }
        let (bytes, work) = drive_svg(plan, limits, cap, funds, false).unwrap();
        let fixture = if medium { "medium" } else { "scoped" };
        std::fs::write(format!("SVG_OUTPUT/{fixture}-{cap}.svg"), &bytes).unwrap();
        eprintln!("SVG cap {cap}, {work} Work, {} bytes", bytes.len());
    }

    fn drive_svg(
        plan: DocumentScenePlan,
        limits: crate::svg_writer::SvgWriteLimits,
        cap: usize,
        funds: &mut funding::Wallet,
        cancel_during_png: bool,
    ) -> Option<(Vec<u8>, u64)> {
        use crate::svg_writer::SvgWriteJob;
        use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};

        let mut job = SvgWriteJob::new(plan, limits);
        let stock = RetainedCloneGrant {
            maximum_items: 1 << 24, maximum_copy_bytes: 1 << 30,
            maximum_capacity_bytes: 1 << 27, maximum_release_bytes: 1 << 27, maximum_depth: 256,
        };
        let grant = RetainedCloneGrant {
            maximum_items: 560, maximum_copy_bytes: 1_048_274,
            maximum_capacity_bytes: 25_165_824, maximum_release_bytes: 1_032_192, maximum_depth: 64,
        };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), stock, || Some(0), u64::MAX, 1 << 31);
        let mut previous = 0;
        let mut complete = false;
        for _ in 0..250_000 {
            assert!(job.result().is_err());
            let progress = caller.bare_turn(grant, |cx| cx.with_original_work_loan(cap as u64, u64::MAX, |cx| {
                let before = cx.fuel_remaining();
                let progress = job.advance_original(cx).unwrap();
                assert!(before - cx.fuel_remaining() <= cap as u64);
                Ok(progress)
            })).unwrap();
            assert!(progress.work >= previous && progress.work - previous <= cap as u64);
            previous = progress.work;
            if cancel_during_png && previous > 8192 && job.fixture_encoding_pending() {
                job.cancel();
                assert!(job.result().is_err());
                let (owner, pages) = job.into_retirement();
                assert!(pages.is_none());
                caller.retire_exact();
                crate::byte_writer::physical_close(owner);
                eprintln!("SVG cancelled during PNG after {previous} Work and retired without output");
                return None;
            }
            if progress.done {
                complete = true;
                break;
            }
        }
        assert!(complete && !cancel_during_png, "SVG action did not reach its expected endpoint at cap {cap}, charged {previous}");
        caller.retire_exact();
        let bytes: Vec<_> = job.result().unwrap().iter().flatten().copied().collect();
        let (owner, pages) = job.into_retirement();
        crate::byte_writer::physical_close(owner);
        funds.close_owned(pages.unwrap());
        Some((bytes, previous))
    }
