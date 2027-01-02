//! 🌊️ The browser module of `semio-s-spatial-kernel-semio-session`: links the library and owns its `BrowserSession` wasm-bindgen export.

extern crate semio_s_spatial_kernel_semio_session as _;

/// 🌐️ `BrowserSession` over one owned geometry session capture. Browser-only: `target_arch = "wasm32"` is also true for `wasm32-wasip2`.
#[cfg(all(target_arch = "wasm32", not(target_env = "p2")))]
mod browser {
    use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneStep};
    use semio_framework_value::{AuthoringWallet, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
    use semio_s_spatial_kernel_semio_session::{ExactPreview, ExactPreviewFloatBuffer, ExactPreviewIndexBuffer, ExactPreviewStep, ExactSolidJob, ExactSolidJobStep, Session, SessionCapture};
    use wasm_bindgen::prelude::*;

    const CLOSE_STEP_WORK: u64 = 1024;
    const EXACT_STEP_BYTES: usize = 8 << 20;
    const EXACT_STEP_DEPTH: usize = 4096;
    const EXACT_STOCK: RetainedCloneGrant = RetainedCloneGrant {
        maximum_items: 1 << 22,
        maximum_copy_bytes: 128 << 20,
        maximum_capacity_bytes: 64 << 20,
        maximum_release_bytes: 64 << 20,
        maximum_depth: EXACT_STEP_DEPTH,
    };

    enum ExactSolidInput<'a> {
        Difference { stock: &'a str, cutter: &'a str },
        Placement { source: &'a str, affine: [[f64; 4]; 3] },
    }

    struct BrowserExactSolid {
        cursor: ExactSolidJob,
        wallet: AuthoringWallet,
        result: Option<String>,
        admission_failure: Option<ValueError>,
        closing: bool,
        cancelled: bool,
    }

    struct BrowserExactPreview {
        handle: String,
        cursor: ExactPreview,
        wallet: AuthoringWallet,
        admission_failure: Option<ValueError>,
        ready: bool,
        closing: bool,
    }

    fn exact_step_grant(demand: RetirementDemand) -> Result<(RetainedCloneGrant, u64), JsValue> {
        if [demand.copy_bytes, demand.capacity_bytes, demand.release_bytes].iter().any(|bytes| *bytes > EXACT_STEP_BYTES)
            || demand.depth > EXACT_STEP_DEPTH
        {
            return Err(JsValue::from_str("geometry.exact-solid-step-limit"));
        }
        let grant = RetainedCloneGrant {
            maximum_copy_bytes: demand.copy_bytes,
            maximum_capacity_bytes: demand.capacity_bytes,
            maximum_release_bytes: demand.release_bytes,
            maximum_depth: demand.depth,
            maximum_items: 1,
        };
        Ok((grant, CLOSE_STEP_WORK.max(demand.step_work().saturating_mul(2))))
    }

    fn post_preview_turn(wallet: &mut AuthoringWallet, outcome: Result<RetainedCloneProgress, ValueError>) -> Result<(), JsValue> {
        let progress = match &outcome { Ok(progress) => *progress, Err(error) => error.retained_progress() };
        wallet.post(progress).map_err(value_error)?;
        outcome.map(|_| ()).map_err(value_error)
    }

    fn value_error(error: ValueError) -> JsValue { JsValue::from_str(&error.to_string()) }

    #[wasm_bindgen]
    pub struct BrowserSession {
        session: SessionCapture,
        exact_job: Option<BrowserExactSolid>,
        preview_job: Option<BrowserExactPreview>,
    }
    impl BrowserSession {
        fn geometry_job_active(&self) -> bool { self.exact_job.is_some() || self.preview_job.is_some() }

        fn ready_exact_preview(&self) -> Result<(&Session, &BrowserExactPreview), JsValue> {
            let session = self.session.session().ok_or_else(|| JsValue::from_str("geometry.session-closed"))?;
            let job = self.preview_job.as_ref().filter(|job| job.ready && !job.closing)
                .ok_or_else(|| JsValue::from_str("geometry.exact-preview-not-ready"))?;
            Ok((session, job))
        }

        fn start_exact_solid(&mut self, input: ExactSolidInput<'_>) -> Result<(), JsValue> {
            let session = self.session.session().ok_or_else(|| JsValue::from_str("geometry.session-closed"))?;
            if self.geometry_job_active() { return Err(JsValue::from_str("geometry.exact-solid-active")); }
            let demand = match &input {
                ExactSolidInput::Difference { stock, cutter } => ExactSolidJob::admission_demand(session, stock, cutter),
                ExactSolidInput::Placement { source, affine: _ } => ExactSolidJob::placement_demand(session, source),
            }.map_err(value_error)?;
            let (grant, work) = exact_step_grant(demand)?;
            let mut wallet = AuthoringWallet::new(EXACT_STOCK, 1 << 42);
            let mut slot = None;
            let admission = wallet.run_invoked(grant, work, |effect| {
                let effect = &mut effect.nested_within(grant, work);
                match input {
                    ExactSolidInput::Difference { stock, cutter } => ExactSolidJob::admit(session, stock, cutter, &mut slot, effect),
                    ExactSolidInput::Placement { source, affine } => ExactSolidJob::admit_placement(session, source, affine, &mut slot, effect),
                }
            });
            let failure = match admission {
                Ok(Some(turn)) => turn.output.and_then(|progress| wallet.post(progress)).err(),
                Ok(None) => None,
                Err(error) => Some(error),
            };
            let cursor = slot.ok_or_else(|| failure.as_ref().map_or_else(
                || JsValue::from_str("geometry.exact-solid-admission-refused"),
                |error| JsValue::from_str(&error.to_string()),
            ))?;
            self.exact_job = Some(BrowserExactSolid {
                cursor, wallet, result: None, admission_failure: failure, closing: false, cancelled: false,
            });
            Ok(())
        }
    }

    #[wasm_bindgen]
    impl BrowserSession {
        #[wasm_bindgen(constructor)]
        pub fn new() -> Self { Self { session: SessionCapture::owned(Session::new()), exact_job: None, preview_job: None } }
        pub fn brep_invoke(&self, method: &str, arguments: &str) -> String {
            if self.geometry_job_active() { return "{\"error\":\"geometry.exact-solid-active\"}".into(); }
            self.session.session().map_or_else(||"{\"error\":\"geometry.session-closed\"}".into(),|session|session.brep_invoke_json(method,arguments)) }
        /// 📥️ Sends GLB bytes directly to the owned exact-solid admission path.
        pub fn import_exact_glb(&self, bytes: &[u8]) -> Result<String, JsValue> {
            if self.geometry_job_active() { return Err(JsValue::from_str("geometry.exact-solid-active")); }
            self.session.session().ok_or_else(|| JsValue::from_str("geometry.session-closed"))?
                .import_exact_glb(bytes).map_err(|error| JsValue::from_str(&error.to_string()))
        }
        /// 🧬️ Sends canonical topology bytes to the owned exact-solid admission path.
        pub fn import_exact_topology(&self, bytes: &[u8]) -> Result<String, JsValue> {
            if self.geometry_job_active() { return Err(JsValue::from_str("geometry.exact-solid-active")); }
            self.session.session().ok_or_else(|| JsValue::from_str("geometry.session-closed"))?
                .import_exact_topology(bytes).map_err(|error| JsValue::from_str(&error.to_string()))
        }
        /// 📦️ Sends the original Pack and companion topology through bounded native correspondence and admission.
        pub fn import_exact_topology_with_source(&self, topology: &[u8], source: &[u8]) -> Result<String, JsValue> {
            if self.geometry_job_active() { return Err(JsValue::from_str("geometry.exact-solid-active")); }
            self.session.session().ok_or_else(|| JsValue::from_str("geometry.session-closed"))?
                .import_exact_topology_with_source(topology, source).map_err(|error| JsValue::from_str(&error.to_string()))
        }
        /// 🛡️ Checks strict separation of two claimed original solids, returning false for unknown.
        pub fn exact_solids_disjoint(&self, stock: &str, cutter: &str) -> Result<bool, JsValue> {
            if self.geometry_job_active() { return Err(JsValue::from_str("geometry.exact-solid-active")); }
            self.session.session().ok_or_else(|| JsValue::from_str("geometry.session-closed"))?
                .exact_solids_disjoint(stock, cutter, EXACT_STEP_DEPTH).map_err(value_error)
        }
        /// 🪚️ Starts a certified difference between handles admitted by this session.
        pub fn begin_exact_difference(&mut self, stock: &str, cutter: &str) -> Result<(), JsValue> {
            self.start_exact_solid(ExactSolidInput::Difference { stock, cutter })
        }
        /// 🧭️ Starts certified placement from a finite row-major 3×4 affine array.
        pub fn begin_exact_placement(&mut self, source: &str, row_major: &[f64]) -> Result<(), JsValue> {
            let values: &[f64; 12] = row_major.try_into().map_err(|_| JsValue::from_str("geometry.exact-affine"))?;
            let affine = std::array::from_fn(|row| std::array::from_fn(|column| values[row * 4 + column]));
            self.start_exact_solid(ExactSolidInput::Placement { source, affine })
        }
        /// 🛑️ Schedules rollback or retirement rather than dropping the in-flight native plan.
        pub fn cancel_exact_solid(&mut self) {
            if let Some(job) = &mut self.exact_job {
                job.cancelled = true;
                job.closing = true;
                job.cursor.begin_close();
            }
        }
        /// ⏱️ Drives one funded exact difference or retirement turn.
        pub fn step_exact_solid(&mut self) -> Result<String, JsValue> {
            const WORKING: &str = "{\"phase\":\"working\"}";
            const RETIRING: &str = "{\"phase\":\"retiring\"}";
            const CANCELLED: &str = "{\"phase\":\"cancelled\"}";
            let session = self.session.session().ok_or_else(|| JsValue::from_str("geometry.session-closed"))?;
            let job = self.exact_job.as_mut().ok_or_else(|| JsValue::from_str("geometry.exact-solid-missing"))?;
            if !job.closing {
                if let Some(error) = job.admission_failure.take() { return Err(value_error(error)); }
                let (grant, work) = exact_step_grant(job.cursor.next_demand(session, EXACT_STEP_BYTES).map_err(value_error)?)?;
                let BrowserExactSolid { cursor, wallet, result, closing, .. } = job;
                let output = wallet.run_invoked(grant, work, |effect| {
                    match cursor.step(session, result, &mut effect.nested_within(grant, work))? {
                        ExactSolidJobStep::Working(progress) => Ok::<_, ValueError>(progress),
                        ExactSolidJobStep::Ready(progress) => {
                            cursor.begin_close();
                            *closing = true;
                            Ok(progress)
                        }
                    }
                }).map_err(value_error)?;
                if let Some(turn) = output { wallet.post(turn.output.map_err(value_error)?).map_err(value_error)?; }
                return Ok(if *closing { RETIRING } else { WORKING }.into());
            }
            if !job.cursor.terminal_is_empty() {
                let (grant, work) = exact_step_grant(job.cursor.close_demand(session).map_err(value_error)?)?;
                if let Some(turn) = job.wallet.run_invoked(grant, work, |effect| {
                    job.cursor.close_step(session, &mut effect.nested_within(grant, work))
                }).map_err(value_error)? {
                    job.wallet.post(turn.output.map_err(value_error)?.progress()).map_err(value_error)?;
                }
                return Ok(RETIRING.into());
            }
            if job.cancelled {
                if let Some(handle) = &job.result { session.dispose_geometry(handle).map_err(|error| JsValue::from_str(&error))?; }
                self.exact_job = None;
                return Ok(CANCELLED.into());
            }
            let handle = job.result.take().ok_or_else(|| JsValue::from_str("geometry.exact-solid-result-missing"))?;
            self.exact_job = None;
            use semio_framework_pack_json::{object, to_string, Value};
            Ok(to_string(&object([("phase".into(), Value::String("ready".into())), ("handle".into(), Value::String(handle))])))
        }
        /// 🖼️ Opens the bounded preview of a certified, live result in this session.
        pub fn begin_exact_preview(&mut self, handle: &str, tolerance: f64) -> Result<(), JsValue> {
            if self.geometry_job_active() { return Err(JsValue::from_str("geometry.exact-solid-active")); }
            let session = self.session.session().ok_or_else(|| JsValue::from_str("geometry.session-closed"))?;
            let demand = ExactPreview::admission_demand(session, handle).map_err(value_error)?;
            let (grant, work) = exact_step_grant(demand)?;
            let handle = handle.to_owned();
            let mut slot = None;
            let mut wallet = AuthoringWallet::new(EXACT_STOCK, 1 << 42);
            let admission = wallet.run_invoked(grant, work, |effect| {
                ExactPreview::admit(session, &handle, tolerance, &mut slot, &mut effect.nested_within(grant, work))
            });
            let failure = match admission {
                Ok(Some(turn)) => turn.output.and_then(|progress| wallet.post(progress)).err(),
                Ok(None) => None,
                Err(error) => Some(error),
            };
            let cursor = slot.ok_or_else(|| failure.as_ref().map_or_else(
                || JsValue::from_str("geometry.exact-preview-admission-refused"),
                |error| JsValue::from_str(&error.to_string()),
            ))?;
            self.preview_job = Some(BrowserExactPreview { handle, cursor, wallet, admission_failure: failure, ready: false, closing: false });
            Ok(())
        }
        /// 🛑️ Schedules retirement of the preview scratch state and published display buffers.
        pub fn close_exact_preview(&mut self) {
            if let Some(job) = &mut self.preview_job {
                job.closing = true;
                job.cursor.begin_close();
            }
        }
        /// ⏱️ Drives one funded sample or retirement turn without returning an unbounded payload.
        pub fn step_exact_preview(&mut self) -> Result<String, JsValue> {
            let session = self.session.session().ok_or_else(|| JsValue::from_str("geometry.session-closed"))?;
            let job = self.preview_job.as_mut().ok_or_else(|| JsValue::from_str("geometry.exact-preview-missing"))?;
            if job.closing {
                if job.cursor.terminal_is_empty() {
                    self.preview_job = None;
                    return Ok("{\"phase\":\"closed\"}".into());
                }
                let (grant, work) = exact_step_grant(job.cursor.close_demand(session, EXACT_STEP_BYTES).map_err(value_error)?)?;
                if let Some(turn) = job.wallet.run_invoked(grant, work, |effect| {
                    job.cursor.close_step(session, &mut effect.nested_within(grant, work))
                }).map_err(value_error)? {
                    post_preview_turn(&mut job.wallet, turn.output.map(|output| output.progress()))?;
                }
                return Ok("{\"phase\":\"retiring\"}".into());
            }
            if let Some(error) = job.admission_failure.take() { return Err(value_error(error)); }
            if !job.ready {
                let (grant, work) = exact_step_grant(job.cursor.demand(session, &job.handle).map_err(value_error)?)?;
                let BrowserExactPreview { cursor, handle, wallet, ready, .. } = job;
                let turn = wallet.run_invoked(grant, work, |effect| {
                    match cursor.step(session, handle, &mut effect.nested_within(grant, work))? {
                        ExactPreviewStep::Working(progress) => Ok::<_, ValueError>(progress),
                        ExactPreviewStep::Ready(progress) => { *ready = true; Ok(progress) }
                    }
                }).map_err(value_error)?;
                if let Some(turn) = turn { post_preview_turn(wallet, turn.output)?; }
            }
            if job.ready { return Ok("{\"phase\":\"ready\"}".into()); }
            let (completed, total, _) = job.cursor.progress().unwrap_or_default();
            Ok(format!("{{\"phase\":\"working\",\"completed\":{completed},\"total\":{total}}}"))
        }
        /// 📐️ Copies one bounded geometry scalar range into Wasm's typed-array return value.
        pub fn exact_preview_floats(&self, stream: &str, offset: usize, count: usize) -> Result<Vec<f32>, JsValue> {
            let (session, job) = self.ready_exact_preview()?;
            let buffer = match stream {
                "positions" => ExactPreviewFloatBuffer::Positions,
                "normals" => ExactPreviewFloatBuffer::Normals,
                "edgePositions" => ExactPreviewFloatBuffer::Edges,
                _ => return Err(JsValue::from_str("geometry.exact-preview-stream")),
            };
            job.cursor.floats(session, &job.handle, buffer, offset, count).map(<[f32]>::to_vec).map_err(value_error)
        }
        /// 📎️ Copies one bounded index or provenance range.
        pub fn exact_preview_indices(&self, stream: &str, offset: usize, count: usize) -> Result<Vec<u32>, JsValue> {
            let (session, job) = self.ready_exact_preview()?;
            let buffer = match stream {
                "indices" => ExactPreviewIndexBuffer::Triangles,
                "faceIds" => ExactPreviewIndexBuffer::Faces,
                "edgeIds" => ExactPreviewIndexBuffer::Edges,
                "vertexIds" => ExactPreviewIndexBuffer::Vertices,
                _ => return Err(JsValue::from_str("geometry.exact-preview-stream")),
            };
            job.cursor.indices(session, &job.handle, buffer, offset, count).map(<[u32]>::to_vec).map_err(value_error)
        }
        /// 🧭️ Identifies the ready preview's certified family.
        pub fn exact_preview_family(&self) -> Result<String, JsValue> {
            let (session, job) = self.ready_exact_preview()?;
            job.cursor.family(session, &job.handle).map(str::to_owned).map_err(value_error)
        }
        /// ⭕️ Returns the analytic sphere rim with its sampled edge ordinal.
        pub fn exact_preview_sphere_rim(&self) -> Result<Vec<f64>, JsValue> {
            let (session, job) = self.ready_exact_preview()?;
            job.cursor.sphere_rim(session, &job.handle).map(|rim| rim.to_vec()).map_err(value_error)
        }
        /// 🏷️ Returns the persistent identity of the previewed solid.
        pub fn exact_preview_source_label(&self) -> Result<String, JsValue> {
            let (session, job) = self.ready_exact_preview()?;
            job.cursor.source_label(session, &job.handle).map(|label| label.to_string()).map_err(value_error)
        }
        /// 🏷️ Returns a persistent face or edge identity for an ordinal.
        pub fn exact_preview_component_label(&self, domain: &str, ordinal: usize) -> Result<Option<String>, JsValue> {
            let edge = match domain { "face" => false, "edge" => true, _ => return Err(JsValue::from_str("geometry.exact-preview-domain")) };
            let (session, job) = self.ready_exact_preview()?;
            let label = job.cursor.component_label(session, &job.handle, edge, ordinal).map_err(value_error)?;
            if label.is_some_and(|value| !matches!(value.parse::<u64>(), Ok(n) if n > 0) || value.starts_with('0')) { return Err(JsValue::from_str("geometry.exact-preview-label")); }
            Ok(label.map(str::to_owned))
        }
        /// 🎨️ Identifies the certified source ordinal of an exact face.
        pub fn exact_preview_face_source(&self, face: usize) -> Result<u8, JsValue> {
            let (session, job) = self.ready_exact_preview()?;
            job.cursor.face_source(session, &job.handle, face).map_err(value_error)?
                .ok_or_else(|| JsValue::from_str("geometry.exact-preview-face-source"))
        }
        /// 🎨️ Identifies the certified source ordinal of an orthogonal edge.
        pub fn exact_preview_edge_source(&self, edge: usize) -> Result<u8, JsValue> {
            let (session, job) = self.ready_exact_preview()?;
            job.cursor.edge_source(session, &job.handle, edge).map_err(value_error)?
                .ok_or_else(|| JsValue::from_str("geometry.exact-preview-edge-source"))
        }
        /// 🔢️ Reads the number of cutters attested by the certified topology.
        pub fn exact_preview_cutter_count(&self) -> Result<u8, JsValue> {
            let (session, job) = self.ready_exact_preview()?;
            job.cursor.cutter_count(session, &job.handle).map_err(value_error)
        }
        /// 📐️ Identifies whether an orthogonal edge is a geometric feature.
        pub fn exact_preview_edge_feature(&self, edge: usize) -> Result<bool, JsValue> {
            let (session, job) = self.ready_exact_preview()?;
            job.cursor.edge_is_feature(session, &job.handle, edge).map_err(value_error)?
                .ok_or_else(|| JsValue::from_str("geometry.exact-preview-edge-feature"))
        }
        /// 🪡️ Identifies a periodic analytic seam so it is excluded from plotted boundary edges.
        pub fn exact_preview_edge_seam(&self, edge: usize) -> Result<bool, JsValue> {
            let (session, job) = self.ready_exact_preview()?;
            job.cursor.edge_is_seam(session, &job.handle, edge).map_err(value_error)?
                .ok_or_else(|| JsValue::from_str("geometry.exact-preview-edge"))
        }
        pub fn dispose(&self, handle: &str) -> Result<(), JsValue> {
            if self.geometry_job_active() { return Err(JsValue::from_str("geometry.exact-solid-active")); }
            self.session.session().ok_or_else(||JsValue::from_str("geometry.session-closed"))?.dispose_geometry(handle).map_err(|error|JsValue::from_str(&error)) }
        pub fn begin_close(&self) -> Result<(), JsValue> {
            if self.geometry_job_active() { return Err(JsValue::from_str("geometry.exact-solid-active")); }
            self.session.begin_close();
            Ok(())
        }
        pub fn cancel_close(&self) { self.session.cancel_close(); }
        pub fn resume_close(&self) { self.session.resume_close(); }
        pub fn terminal_is_empty(&self) -> bool { !self.geometry_job_active() && self.session.terminal_is_empty() }
        pub fn next_close_copy_byte_demand(&self)->Result<usize,JsValue> {self.session.next_close_copy_byte_demand().map_err(|error|JsValue::from_str(&error.to_string()))}
        pub fn next_close_capacity_byte_demand(&self,copy:usize)->Result<usize,JsValue> {self.session.next_close_capacity_byte_demand(copy).map_err(|error|JsValue::from_str(&error.to_string()))}
        pub fn next_close_release_byte_demand(&self)->Result<usize,JsValue> {self.session.next_close_release_byte_demand().map_err(|error|JsValue::from_str(&error.to_string()))}
        pub fn next_close_depth_demand(&self)->Result<usize,JsValue> {self.session.next_close_depth_demand().map_err(|error|JsValue::from_str(&error.to_string()))}
        pub fn close_step(&mut self,maximum_items:usize,maximum_copy_bytes:usize,maximum_capacity_bytes:usize,maximum_release_bytes:usize,maximum_depth:usize)->String {
            if self.geometry_job_active() { return "{\"error\":\"geometry.exact-solid-active\"}".into(); }
            let grant = RetainedCloneGrant { maximum_items, maximum_copy_bytes, maximum_capacity_bytes, maximum_release_bytes, maximum_depth };
            let mut wallet = AuthoringWallet::new(grant, u128::from(CLOSE_STEP_WORK));
            let step = wallet.run_invoked(grant, CLOSE_STEP_WORK, |effect| {
                self.session.close_step(&mut effect.nested_within(grant, CLOSE_STEP_WORK))
            }).and_then(|authored| {
                authored.ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "geometry close work was not admitted"))?.output
            });
            match step {
                Ok(step)=>{let progress=step.progress();let phase=if matches!(step,RetainedCloneStep::Complete(_)) {"complete"}else {"pending"};format!("{{\"phase\":\"{phase}\",\"items\":{},\"copyBytes\":{},\"capacityBytes\":{},\"releaseBytes\":{}}}",progress.copied_items,progress.copied_bytes,progress.retained_capacity_bytes,progress.released_bytes)},
                Err(error)=>semio_framework_pack_json::to_string(&semio_framework_pack_json::object([("error".into(),semio_framework_pack_json::Value::String(error.to_string()))])),
            }
        }
    }
}
