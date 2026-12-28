//! 🧪️ A PDF import step does more than one chunk of work.
#[test]
fn a_step_spends_many_chunks(){assert!(super::PDF_WORK_UNITS>=1<<16);}
