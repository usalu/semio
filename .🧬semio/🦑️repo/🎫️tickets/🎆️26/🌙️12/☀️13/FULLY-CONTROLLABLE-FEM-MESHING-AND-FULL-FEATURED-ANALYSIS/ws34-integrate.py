import re,io
B="C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/"
V=B+"🎞️visual-job/"
def edit(path,fn):
    s=open(path,encoding='utf-8').read(); t=fn(s)
    assert t!=s,path
    open(path,'w',encoding='utf-8').write(t)
def imports(s):
    s=s.replace("use semio_s_fem_sparse_ldlt::LdltJob;\n","")
    s=s.replace("use semio_s_fem_sparse::SymmetricPencilConstruction;\n","")
    s=s.replace("use semio_s_fem_sparse_subspace::SubspaceIterationJob;\n","use semio_s_fem_sparse_subspace::BlockEigenJob;\nuse semio_s_fem_sparse_subspace::BlockRight;\n")
    return s
edit(V+"🦀️.rs",imports)
edit(B+"🦀️.rs",imports)
def model(s):
    s=s.replace("    pub(super) modal_build: Option<SymmetricPencilConstruction>,\n    pub(super) ldlt: Option<LdltJob>,\n    pub(super) envelope: semio_s_fem_sparse::EnvelopeScan,\n    pub(super) modal_entries: usize,\n    pub subspace: Option<SubspaceIterationJob>,\n    pub(super) modal_mass: Option<Csr>,\n","    pub subspace: Option<BlockEigenJob>,\n")
    s=s.replace("    pub(super) close_started_jobs: u8,\n","")
    s=s.replace("            modal_build: None,\n            ldlt: None,\n            envelope: semio_s_fem_sparse::EnvelopeScan::new(),\n            modal_entries: 0,\n            subspace: None,\n            modal_mass: None,\n","            subspace: None,\n")
    s=s.replace("            close_started_jobs: 0,\n","")
    s=s.replace("        if let Some(child) = self.ldlt.as_ref() { merge(semio_s_fem_sparse::numerical_close_demand(child)?); }\n        if let Some(child) = self.subspace.as_ref() { merge(semio_s_fem_sparse::numerical_close_demand(child)?); }\n","")
    return s
edit(V+"🧱️model-step/🦀️.rs",model)
def view(s):
    s=s.replace("    BeginLdlt,\n    Envelope,\n    Ldlt,\n    BeginSubspace,\n    Subspace,","    Ldlt,\n    Subspace,")
    s=s.replace("    size_of::<LdltJob>(),\n    size_of::<SubspaceIterationJob>(),","    size_of::<BlockEigenJob>(),")
    return s
edit(V+"🧮️solver-view/🦀️.rs",view)
edit(V+"🧾️contract/🦀️.rs",lambda s:s.replace("Self::PrepareModal | Self::BeginLdlt | Self::Envelope | Self::Ldlt | Self::BeginSubspace | Self::Subspace","Self::PrepareModal | Self::Ldlt | Self::Subspace"))
def staged(s):
    s=re.sub(r"            Fem3dNumericalStage::BeginLdlt => return self.step_begin_ldlt\(operation, context\),\n            Fem3dNumericalStage::Envelope => return self.step_envelope\(context\),\n            Fem3dNumericalStage::Ldlt => return self.step_ldlt\(context\),\n            Fem3dNumericalStage::BeginSubspace => return self.step_begin_subspace\(doc, operation, context\),\n            Fem3dNumericalStage::Subspace => return self.step_subspace\(context\),\n","            Fem3dNumericalStage::Ldlt | Fem3dNumericalStage::Subspace => return self.step_eigen(context),\n",s)
    s=s.replace("Fem3dNumericalStage::BeginBuckling => return self.step_begin_buckling(),","Fem3dNumericalStage::BeginBuckling => return self.step_begin_buckling(),")
    s=s.replace("Fem3dNumericalStage::Buckling => return self.step_buckling(context),","Fem3dNumericalStage::Buckling => return self.step_buckling(doc, operation, context),")
    s=s.replace("Fem3dNumericalStage::BeginModal => return self.step_begin_modal(),","Fem3dNumericalStage::BeginModal => return self.step_begin_modal(doc, operation),")
    s=s.replace("Fem3dNumericalStage::PrepareModal => return self.step_prepare_modal(context),","Fem3dNumericalStage::PrepareModal => return self.step_eigen(context),")
    s=s.replace("Fem3dNumericalStage::Pcg | Fem3dNumericalStage::Ldlt | Fem3dNumericalStage::Subspace)","Fem3dNumericalStage::Pcg | Fem3dNumericalStage::PrepareModal | Fem3dNumericalStage::Ldlt | Fem3dNumericalStage::Subspace)")
    return s
edit(V+"🪜️solve-step/🍓️staged-step/🦀️.rs",staged)
