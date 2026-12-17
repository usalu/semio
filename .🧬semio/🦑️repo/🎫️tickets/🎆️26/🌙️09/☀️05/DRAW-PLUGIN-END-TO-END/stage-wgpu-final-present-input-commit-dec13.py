"""🖼️ Stage the mounted presenter before/after framework input handoff."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
ui = Path('🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine')
engine = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine')
paths = {
    'input': ui / '🏁️ui-state-and-presented-input/🦀️.rs',
    'ledger': engine / '🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🎯️chrome-ledger/🦀️.rs',
    'shell': engine / '🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪀️view-panels/🖱️pointer-input/🦀️.rs',
}
bases = {key: sha256(path.read_bytes()).hexdigest() for key, path in paths.items()}
sources = {key: path.read_text() for key, path in paths.items()}
with ZipFile(generated / 'wgpu-retained-scene-frame-dec13.zip') as archive:
    manifest = json.loads(archive.read('stage.json'))
    path = paths['input'].as_posix()
    assert manifest['bases'][path] == bases['input']
    sources['input'] = archive.read('tree/' + path).decode()
with ZipFile(generated / 'wgpu-present-commit-authority-dec13.zip') as archive:
    manifest = json.loads(archive.read('stage.json'))
    components = dict(presenter='/🎬️present-step-inner/',gate='/🛡️presentation-gate/')
    for key, marker in components.items():
        path, = [name for name in manifest['bases'] if marker in name]
        paths[key] = Path(path)
        bases[key] = manifest['bases'][path]
        assert sha256(paths[key].read_bytes()).hexdigest() == bases[key]
        sources[key] = archive.read('tree/' + path).decode()
assert all(len(str(path.resolve())) <= 256 for path in paths.values())

def replace(key, anchor, update):
    """🔏 Replace a unique authored span."""
    body = sources[key]
    if '\r\n' in body:
        anchor, update = (s.replace('\n', '\r\n') for s in (anchor, update))
    assert body.count(anchor) == 1, (key, anchor)
    sources[key] = body.replace(anchor, update)

replace('gate', '''impl PreparedRenderAcknowledgement<'_> {
    /// 🏁''', '''impl PreparedRenderAcknowledgement<'_> {
    pub fn packet(&self) -> &PreparedRenderPacket {
        &self.pending.as_ref().expect("borrowed acknowledgement owns the pending packet").packet
    }

    /// 🏁''')
replace('input', '''    pub fn acknowledge_presented_input(&mut self, witness: u64) -> bool {
        if self.windows.values().any(|window|window.presented_source.is_some()){return false}
        if !self.presented_input_candidate_matches(witness) {
            return false;
        }
        for window''', '''    pub fn acknowledge_presented_input(&mut self, witness: u64) -> bool {
        self.acknowledge_presented_input_after(witness, || Ok::<(), std::convert::Infallible>(()))
            .unwrap_or_else(|never| match never {})
    }

    /// 🔒 Makes the final platform turn while the checked input candidate is borrowed exclusively.
    pub fn acknowledge_presented_input_after<E>(
        &mut self, witness: u64, present: impl FnOnce() -> Result<(), E>,
    ) -> Result<bool, E> {
        if self.windows.values().any(|window| window.presented_source.is_some())
            || !self.presented_input_candidate_matches(witness)
        {
            return Ok(false);
        }
        present()?;
        for window''')
body = sources['input']
start = body.index('    pub fn acknowledge_presented_input_after')
end = body.index('\n    pub fn ', start + 10)
method = body[start:end]
terminal = method.rfind('        true\n    }')
assert terminal != -1, method[-600:]
sources['input'] = body[:start] + method[:terminal] + method[terminal:].replace('        true\n    }','        Ok(true)\n    }',1) + body[end:]

replace('ledger', '''pub fn acknowledge_presented_input(witness: u64) -> bool {
    let visible''', '''pub fn acknowledge_presented_input(witness: u64) -> bool {
    acknowledge_presented_input_after(witness, || Ok::<(), std::convert::Infallible>(()))
        .unwrap_or_else(|never| match never {})
}

/// 🔒 Guards the scene interaction and input witnesses through one final platform opportunity.
pub fn acknowledge_presented_input_after<E>(
    witness: u64, present: impl FnOnce() -> Result<(), E>,
) -> Result<bool, E> {
    let visible''')
replace('ledger', '''        if SCENE_INTENTS.with(|cell| cell.borrow().blocks_presented_candidate(&engine, witness)) {
            return (false, Vec::new());
        }
        let editor_rebase''', '''        SCENE_INTENTS.with(|intent_cell| {
        let scene_intents = intent_cell.borrow();
        if scene_intents.blocks_presented_candidate(&engine, witness) {
            return Ok((false, Vec::new()));
        }
        let editor_rebase''')
replace('ledger', '''            if !engine.acknowledge_presented_input(witness) {
                return false;
            }
            let mut index''', '''            if !engine.acknowledge_presented_input_after(witness, present)? {
                return Ok(false);
            }
            let mut index''')
replace('ledger', '''            });
            true
        });
        if acknowledged {
            commit_presented_editor_rebase(editor_rebase);''', '''            });
            Ok(true)
        })?;
        drop(scene_intents);
        if acknowledged {
            commit_presented_editor_rebase(editor_rebase);''')
replace('ledger', '''        (acknowledged, retired_canvas_hosts)
    });
    for host_id in retired_canvas_hosts {
        semio_renderer_wgpu_scene_state::request_canvas_pointer_gesture_cancel_for_host(&host_id);
    }
    acknowledged
}''', '''        Ok((acknowledged, retired_canvas_hosts))
        })
    })?;
    for host_id in retired_canvas_hosts {
        semio_renderer_wgpu_scene_state::request_canvas_pointer_gesture_cancel_for_host(&host_id);
    }
    Ok(acknowledged)
}''')
body = sources['ledger']
start = body.index('        let scene_intents = intent_cell.borrow();', body.index('pub fn acknowledge_presented_input_after'))
end = body.index('        })\n    })?;\n    for host_id', start)
sources['ledger'] = body[:start] + ''.join('    ' + line if line.strip() else line for line in body[start:end].splitlines(keepends=True)) + body[end:]

replace('shell', '''    pub fn acknowledge_presented_input(&mut self, input: &mut InputState<ActionDescriptor>, witness: PresentedInputCandidateWitness) -> bool {
        if !self.input.presented_input_candidate_matches(witness) {
            return false;
        }
        if !semio_renderer_wgpu_ui_engine_dump::chrome_ledger::acknowledge_presented_input(witness.0) {
            return false;
        }''', '''    pub fn acknowledge_presented_input(&mut self, input: &mut InputState<ActionDescriptor>, witness: PresentedInputCandidateWitness) -> bool {
        self.acknowledge_presented_input_after(input, witness, || Ok::<(), std::convert::Infallible>(()))
            .unwrap_or_else(|never| match never {})
    }

    /// 🎞️ Accepts graphics under the same retained input witness used for publication.
    pub fn acknowledge_presented_input_after<E>(
        &mut self, input: &mut InputState<ActionDescriptor>, witness: PresentedInputCandidateWitness,
        present: impl FnOnce() -> Result<(), E>,
    ) -> Result<bool, E> {
        if !self.input.presented_input_candidate_matches(witness) {
            return Ok(false);
        }
        if !semio_renderer_wgpu_ui_engine_dump::chrome_ledger::acknowledge_presented_input_after(witness.0, present)? {
            return Ok(false);
        }''')
replace('shell', '''        true
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn publish_retained_hit_registry''', '''        Ok(true)
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn publish_retained_hit_registry''')
replace('presenter', '''                let Some(gpu_cursor) = cursor.gpu_cursor.as_mut() else { return Ok(AppPresentStep::Pending) };
                let outcome = self.gpu.prepared_present_step(packet, gpu_cursor);
                if let Some(diagnostic) = gpu_cursor.take_present_diagnostic() {
                    log_debug_once_per_transition("present-completed-timing", true, &format!("prepared surface completion timing: {diagnostic:?}"));
                }''', '''                let Some(gpu_cursor) = cursor.gpu_cursor.as_mut() else { return Ok(AppPresentStep::Pending) };
                let outcome = self.gpu.prepared_present_step(packet, gpu_cursor);''')
replace('presenter', '''                    Ok(true) => cursor.phase = AppPresentPhase::CloseGpu,
                    Ok(false) => {}''', '''                    Ok(true) => {
                        cursor.phase = AppPresentPhase::Aborted;
                        return Err("prepared GPU completed before its gated platform opportunity".to_owned());
                    }
                    Ok(false) => {}''')
replace('presenter', '''                    cursor.phase = AppPresentPhase::Acknowledge;
                    return Ok(AppPresentStep::Pending);
                };
                gpu_cursor.begin_close();
                if gpu_cursor.close_step() {
                    cursor.gpu_cursor = None;
                    cursor.phase = AppPresentPhase::Acknowledge;
                }''', '''                    cursor.phase = AppPresentPhase::Media;
                    return Ok(AppPresentStep::Pending);
                };
                gpu_cursor.begin_close();
                if gpu_cursor.close_step() {
                    cursor.gpu_cursor = None;
                    cursor.phase = AppPresentPhase::Media;
                }''')
replace('presenter', '''                if !semio_renderer_wgpu_shell_view_panels::PanelsViewCtx::of(shell).acknowledge_presented_input(input, input_candidate) {
                    return Ok(AppPresentStep::Pending);
                }
                let mut replacement = gate_acknowledgement.commit();
                raster_release.commit();
                cursor.has_animated_primitives = has_animated_primitives;''', '''                let Some(gpu_cursor) = cursor.gpu_cursor.as_mut().filter(|gpu| gpu.is_ready_for_platform_present()) else {
                    cursor.phase = AppPresentPhase::Aborted;
                    return Err("prepared GPU final opportunity was missing".to_owned());
                };
                let result = semio_renderer_wgpu_shell_view_panels::PanelsViewCtx::of(shell)
                    .acknowledge_presented_input_after(input, input_candidate, || {
                        if self.gpu.prepared_present_step(gate_acknowledgement.packet(), gpu_cursor)? {
                            Ok(())
                        } else {
                            Err("prepared GPU final opportunity did not complete".to_owned())
                        }
                    });
                match result {
                    Ok(false) => return Ok(AppPresentStep::Pending),
                    Err(error) => {
                        drop(gate_acknowledgement);
                        drop(raster_release);
                        cursor.frame.packet = self.gate.abort_pending();
                        cursor.phase = AppPresentPhase::Aborted;
                        return Err(format!("prepared frame submit step: {error}"));
                    }
                    Ok(true) => {}
                }
                let mut replacement = gate_acknowledgement.commit();
                raster_release.commit();
                if let Some(diagnostic) = gpu_cursor.take_present_diagnostic() {
                    log_debug_once_per_transition("present-completed-timing", true, &format!("prepared surface completion timing: {diagnostic:?}"));
                }
                cursor.has_animated_primitives = has_animated_primitives;''')
replace('presenter', '''                self.retirement = Some(AppPresentedRetirement::commit(replacement.take_previous(), raster_witness));
                cursor.phase = AppPresentPhase::Media;''', '''                self.retirement = Some(AppPresentedRetirement::commit(replacement.take_previous(), raster_witness));
                cursor.phase = AppPresentPhase::CloseGpu;''')
replace('presenter', '''                if !self.raster_operation_authority.matches(raster_witness) {
                    cursor.frame.packet = self.gate.abort_pending();
                    cursor.witness = None;
                    cursor.phase = AppPresentPhase::Aborted;
                    return Err("raster operation authority was stale before submit".to_string());
                }''', '''                if cursor.gpu_cursor.as_ref().is_some_and(|gpu| gpu.is_ready_for_platform_present()) {
                    cursor.phase = AppPresentPhase::Acknowledge;
                    return Ok(AppPresentStep::Pending);
                }
                if !self.raster_operation_authority.matches(raster_witness) {
                    cursor.frame.packet = self.gate.abort_pending();
                    cursor.witness = None;
                    cursor.phase = AppPresentPhase::Aborted;
                    return Err("raster operation authority was stale before submit".to_string());
                }''')
replace('presenter', '''                if !self.raster_operation_authority.matches(raster_witness) || raster_witness.scene_revision != packet.scene_revision() || raster_witness.preview_generation != packet.preview_generation() {''',
        '''                if raster_witness.scene_revision != packet.scene_revision() || raster_witness.preview_generation != packet.preview_generation() {''')
manifest = dict(version=1, id='wgpu-final-present-input-commit-dec13', lane='agent',
                title='Accept The Platform Surface With Its Checked Input Candidate',
                bases={path.as_posix(): bases[key] for key, path in paths.items()})
entries = {'stage.json': json.dumps(manifest, ensure_ascii=False).encode()}
entries.update(('tree/' + path.as_posix(), sources[key].encode()) for key, path in paths.items())
out = generated / 'wgpu-final-present-input-commit-dec13.zip'
with ZipFile(out, 'w', ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name), entries[name], compress_type=ZIP_DEFLATED)
with ZipFile(out) as archive:
    assert archive.testzip() is None
print(json.dumps(dict(stage=sha256(out.read_bytes()).hexdigest(), paths=len(bases)), ensure_ascii=False))
