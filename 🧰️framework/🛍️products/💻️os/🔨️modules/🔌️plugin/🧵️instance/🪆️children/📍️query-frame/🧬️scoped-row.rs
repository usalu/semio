//! 🧵️ Exact Store-bound scoped child-row query.

pub fn child_row_for_parent_paid<'a, A: semio_plugin_decl_app::ArtifactApp>(root: &store::ArtifactStore<A::Snapshot, A::Mutation>, read: &'a store::os_store::snapshot_read::SnapshotRead<A::Snapshot>, parent_id: &str, index: usize, frame: &mut semio_plugin_decl_surface::ChildRestoreProjection<'a>, output: &mut semio_plugin_decl_surface::InlineChildRowSlot, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<semio_plugin_decl_surface::ChildRowQueryStep, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedWorkOutcome, ValueError, ValueRefusalKind};
        use semio_plugin_decl_surface::ChildRowQueryStep;
        let start = effect.performed_work();
        *progress = semio_framework_value::RetainedCloneProgress::default();
        let result = (|| {
            if !output.terminal_is_empty() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child query output is occupied")) }
            let generation = root.cursor.generation(&root.wire);
            let revision = root.cursor.content_revision(&root.wire);
            let projection_demand = A::child_restore_projection_paid_demand().ok_or_else(|| ValueError::literal(ValueRefusalKind::UnsupportedOwner, "app did not quote a child projection"))?;
            if parent_id.is_empty() || parent_id.len() > 256 || A::DOCUMENT_SCHEMA.len() > 256 { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child query parent identity is invalid")) }
            let source_work = (4 * (parent_id.len() + A::DOCUMENT_SCHEMA.len()) + 32) as u64;
            if effect.remaining_work_units()? < source_work { return Ok(ChildRowQueryStep::Pending) }
            if !effect.performed(source_work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "child query source check exceeded work")) }
            let valid = || !root.log.envelope_detached && root.log.envelope.id == parent_id && root.log.envelope.schema == A::DOCUMENT_SCHEMA
                && root.cursor.generation(&root.wire) == generation && root.cursor.content_revision(&root.wire) == revision
                && root.owners.snapshot_read_leases.owns_read(read) && read.commit_authority_matches(generation, revision)
                && read.try_get().is_some_and(|snapshot| std::ptr::eq(snapshot, root.snapshot_ref()));
            if !valid() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child query source is stale or foreign")) }
            let snapshot = read.try_get().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "child query read is absent"))?;
            let before = effect.performed_work();
            let selected = A::child_restore_row_scoped(snapshot, index, frame, effect, progress);
            if selected.work != effect.performed_work().saturating_sub(before) || progress.copied_items > 1 || progress.copied_bytes > projection_demand.copy_bytes || progress.copied_bytes > effect.grant().maximum_copy_bytes || progress.retained_capacity_bytes != 0 || progress.released_bytes != 0 { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "scoped child query receipt exceeds its grant")) }
            if !valid() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child query source changed during projection")) }
            let Some(row) = selected.result? else { return Ok(ChildRowQueryStep::Pending) };
            let Some((slot, fields)) = row else { return Ok(ChildRowQueryStep::End) };
            let copied = semio_plugin_decl_surface::copy_child_row_fields_paid(slot, fields, projection_demand.copy_bytes, output, effect, progress);
            let step = copied.result?;
            if step == ChildRowQueryStep::Ready {
                if root.log.envelope_detached || root.log.envelope.id != parent_id || root.log.envelope.schema != A::DOCUMENT_SCHEMA
                    || root.cursor.generation(&root.wire) != generation || root.cursor.content_revision(&root.wire) != revision
                    || !root.owners.snapshot_read_leases.owns_read(read) || !read.commit_authority_matches(generation, revision)
                    || !read.try_get().is_some_and(|snapshot| std::ptr::eq(snapshot, root.snapshot_ref()))
                { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child query source changed before handoff")) }
                output.publish_staged()?;
                progress.copied_bytes += 1;
            }
            Ok(step)
        })();
        RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(start) }
    }


pub fn child_row_with_owned_frame_paid<'a, A: semio_plugin_decl_app::ArtifactApp>(root: &store::ArtifactStore<A::Snapshot, A::Mutation>, read: &'a store::os_store::snapshot_read::SnapshotRead<A::Snapshot>, parent_id: &str, index: usize, owner: &mut super::children_query_frame::OwnedChildQueryFrame<'a>, output: &mut semio_plugin_decl_surface::InlineChildRowSlot, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<semio_plugin_decl_surface::ChildRowQueryStep>, semio_framework_job::OriginalTurnFailure> {
        let frame = owner.frame_mut(cx)?;
        if cx.is_cancelled() || cx.should_yield() { return Ok(None) }
        let grant = cx.retained_grant();
        let mut progress = semio_framework_value::RetainedCloneProgress::default();
        let Some((turn, _)) = cx.with_original_effect(grant, |_, effect| child_row_for_parent_paid::<A>(root, read, parent_id, index, frame, output, effect, &mut progress))? else { return Ok(None) };
        cx.consume_retained(progress)?;
        Ok(Some(turn.result?))
    }

