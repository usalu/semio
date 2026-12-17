p="C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/🎞️visual-job/🪜️solve-step/🍓️staged-step/🎼️modal-and-publication-stages/🦀️.rs"
s=open(p,encoding='utf-8').read()
a=s.index("    /// 🌀 Begins the geometric stiffness")
b=s.index("    /// 📚 Reads one mode scalar.")
new='''    /// 🌀 Begins the geometric stiffness assembly of the buckling pencil.
    pub(super) fn step_begin_buckling(&mut self) -> Result<bool, Fem3dNumericalFailure> {
        self.buckling_secondary = Some(SecondaryAssembly::default());
        self.stage = Fem3dNumericalStage::Buckling;
        Ok(false)
    }

    /// 🏛 Assembles the negated geometric stiffness in the free-equation order and pairs it with the elastic stiffness in the block eigen solve.
    pub(super) fn step_buckling(&mut self, doc: &Fem3dSnapshot, operation: semio_framework_job::Operation, context: &mut StepContext<'_>) -> Result<bool, Fem3dNumericalFailure> {
        let pcg = &self.pcg;
        let reference = |index: usize| pcg.as_ref()?.visual_scalar(index).map(|scalar| scalar.displacement);
        let coefficient = |element: &Elements, positions: &[[f64; 3]], displacement: &[f64], row: usize, column: usize| element.mounted_geometric_stiffness_cell(&ElementContext { positions: positions.to_vec() }, displacement, row, column).map(|value| -value);
        let assembled = self.csr_build.as_ref().ok_or_else(|| b"fem3d.numerical-buckling-assembly".to_vec())?;
        let secondary = self.buckling_secondary.as_mut().ok_or_else(|| b"fem3d.numerical-buckling-secondary".to_vec())?;
        if !secondary.step(assembled, Some(&reference as &dyn Fn(usize) -> Option<f64>), coefficient, context).map_err(|_| b"fem3d.numerical-buckling-assembly".to_vec())? {
            return Ok(false);
        }
        let Some((second, progress)) = secondary.take_complete(context.retained_grant()) else { return Ok(false) };
        context.consume_retained(progress).map_err(|_| b"fem3d.numerical-buckling-transfer".to_vec())?;
        let stiffness = self.pcg.as_mut().and_then(PcgJob::take_completed_matrix).ok_or_else(|| b"fem3d.numerical-modal-matrix".to_vec())?;
        self.buckling_secondary = None;
        self.begin_eigen(doc, operation, stiffness, BlockRight::General(second))
    }

    /// 🎵 Begins the modal analysis.
    pub(super) fn step_begin_modal(&mut self, doc: &Fem3dSnapshot, operation: semio_framework_job::Operation) -> Result<bool, Fem3dNumericalFailure> {
        let matrix = self.pcg.as_mut().and_then(PcgJob::take_completed_matrix).ok_or_else(|| b"fem3d.numerical-modal-matrix".to_vec())?;
        let mass = std::mem::take(&mut self.modal_free_mass);
        self.begin_eigen(doc, operation, matrix, BlockRight::Diagonal(mass))
    }

    /// 🌬️ Hands the stiffness and the right matrix to the block eigen job and enters its first stage.
    fn begin_eigen(&mut self, doc: &Fem3dSnapshot, operation: semio_framework_job::Operation, stiffness: Csr, right: BlockRight) -> Result<bool, Fem3dNumericalFailure> {
        let modes = self.eigen_index().checked_add(1).ok_or_else(|| b"fem3d.numerical-modal-order".to_vec())?;
        if stiffness.n == 0 || modes > stiffness.n { return Err((b"fem3d.numerical-modal-order".to_vec()).into()); }
        let settings = semio_s_artifact_fem_3d_engine::fem3d_engine::solver_settings::solver_settings(doc);
        self.subspace = Some(BlockEigenJob::new(operation, stiffness, right, modes, settings.eigen_max_iterations, settings.eigen_tolerance, semio_s_fem_analyses_model::MOUNTED_EIGEN_OWNER_BYTES));
        self.stage = Fem3dNumericalStage::PrepareModal;
        Ok(false)
    }

    /// 🌬️ Steps the block eigen job: gather, order and symbolic factorization (`PrepareModal`), the numeric factor (`Ldlt`), the shift estimate and the block iteration (`Subspace`).
    pub(super) fn step_eigen(&mut self, context: &mut StepContext<'_>) -> Result<bool, Fem3dNumericalFailure> {
        let job = self.subspace.as_mut().ok_or_else(|| b"fem3d.numerical-subspace".to_vec())?;
        if job.step(context).map_err(|detail| detail.to_vec())? {
            self.node_cursor = 0;
            self.scalar_axis = 0;
            self.stage = Fem3dNumericalStage::ReadModeScalar;
        } else {
            self.stage = match job.phase() {
                BlockPhase::Numeric => Fem3dNumericalStage::Ldlt,
                BlockPhase::Initialize | BlockPhase::Shift | BlockPhase::Iterate | BlockPhase::Done => Fem3dNumericalStage::Subspace,
                _ => Fem3dNumericalStage::PrepareModal,
            };
        }
        Ok(false)
    }

'''
s=s[:a]+new+s[b:]
s=s.replace("self.subspace.as_ref().map_or((0, 0, 0.0, true), SubspaceIterationJob::visual_progress)","self.subspace.as_ref().map_or((0, 0, 0.0, true), BlockEigenJob::visual_progress)")
s=s.replace("use semio_s_fem_payload_turns::NumericalStep;\n","use semio_s_fem_sparse_subspace::BlockPhase;\n",1)
open(p,'w',encoding='utf-8').write(s)
