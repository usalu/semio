use super::*;
use semio_s_artifact_stdio_semio_document::schema::snapshot::{DocBlock, DocRun};

#[semio_framework_async_macros::async_test]
async fn writes_what_the_exchange_writes() {
    let source = SemioDocumentSnapshot { blocks: vec![DocBlock::Heading { level: 1, style_id: None, runs: vec![DocRun::plain("Title")] }, DocBlock::paragraph("Body")], ..SemioDocumentSnapshot::default() };
    let through_leaf = ::semio_framework_async::poll::resolve_ready(SemioDocumentToDocx::serialize(&source)).expect("serialize");
    assert_eq!(through_leaf, word::snapshot(&source, &mut Losses::default()).expect("exchange"));
}
