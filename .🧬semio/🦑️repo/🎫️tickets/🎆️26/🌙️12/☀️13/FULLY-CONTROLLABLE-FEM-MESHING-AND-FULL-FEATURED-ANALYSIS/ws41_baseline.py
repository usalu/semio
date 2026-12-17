import sys, shutil
from ws41_edit import *
T="C:/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FULLY-CONTROLLABLE-FEM-MESHING-AND-FULL-FEATURED-ANALYSIS/"
d="C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/"
B=T+"🗑️generated/ws41/new/"
files={"eigen-stages.rs":"🎼️eigen-stages/🦀️.rs","tests-eigen.rs":"🧪️tests/🎼️eigen/🦀️.rs","close.rs":"🧹️mounted-state-close/🦀️.rs","preparation.rs":"🗂️mounted-state-and-preparation/🦀️.rs"}
if sys.argv[1]=="old":
    for a,b in files.items(): shutil.copy(d+b,B+a)
    s,_=load(T+"ws41_old_eigen_stages.rs"); save(d+files["eigen-stages.rs"],s,True)
    sub(d+files["close.rs"],[("if let Some(step) = eigen.close_step(child) { return Ok(step); }","if let Some(step) = eigen.close_step(cx, child)? { return Ok(step); }")])
    sub(d+files["preparation.rs"],[("        if let Some(eigen) = self.eigen.as_ref() { eigen.close_demands(demand)?; }\n","")]) if False else None
    s,c=load(d+files["preparation.rs"])
    a="        if let Some(child) = self.pcg_build.as_ref() { merge_close_demand(demand, child.close_demand()?); }\n"
    assert s.count(a)==1
    s=s.replace(a,a+"        if let Some(eigen) = self.eigen.as_ref() { eigen.close_demands(demand)?; }\n"); save(d+files["preparation.rs"],s,c)
    sub(d+files["tests-eigen.rs"],[
     ("    assert_eq!(session.stage, MountedStage::CommitReady, \"the run stopped at {}/{} of its progress\", session.visual.progress_completed, session.visual.progress_total);","    let phase = session.eigen.as_ref().map(|eigen| eigen.phase);\n    assert_eq!(session.stage, MountedStage::CommitReady, \"the run stopped in eigen phase {phase:?} at {}/{} of its progress\", session.visual.progress_completed, session.visual.progress_total);"),
     ("    let eigenvalues = session.eigen.as_ref().map_or_else(Vec::new, |eigen| eigen.eigenvalues().into_iter().take(mode_index + 1).collect());\n    let envelope = session.eigen.as_ref().map_or(0, MountedEigen::factor_entries);","    let eigenvalues = session.eigen.as_ref().map_or_else(Vec::new, |eigen| eigen.eigenvalues().into_iter().take(mode_index + 1).collect());\n    let envelope = session.eigen.as_ref().map_or(0, |eigen| eigen.envelope_bound);\n    let entries = session.eigen.as_ref().map_or(0, |eigen| eigen.entries);"),
     ("    envelope: usize,\n","    envelope: usize,\n    entries: usize,\n"),
     ("    EigenRun { eigenvalue, eigenvalues, outcome, envelope }","    EigenRun { eigenvalue, eigenvalues, outcome, envelope, entries }"),
     ("    assert!(run.envelope > equations, \"the {} factor entries were measured\", run.envelope);\n    assert!(semio_s_fem_sparse::eigen_storage_admits(equations, modes, equations * 14, run.envelope,","    assert!(run.envelope > 0 && run.entries > equations);\n    assert!(semio_s_fem_sparse::eigen_storage_admits(equations, modes, run.entries, run.envelope,"),
     ("    assert!(!MountedEigen::admits(usize::MAX, 0, 0));","    assert!(MountedEigen::admits_factor(21_000, 21_000 * 14, 2, 21_000 * 250));\n    assert!(!MountedEigen::admits(usize::MAX, 0, 0));"),
    ])
else:
    for a,b in files.items(): shutil.copy(B+a,d+b)
