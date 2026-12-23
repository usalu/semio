use super::*;
use semio_s_artifact_stdio_semio_document::schema::snapshot::{DocBlock, DocRun};

#[semio_framework_async_macros::async_test]
async fn reads_what_the_exchange_reads() {
    let document = SemioDocumentSnapshot { blocks: vec![DocBlock::Heading { level: 1, style_id: None, runs: vec![DocRun::plain("Title")] }, DocBlock::paragraph("Body")], ..SemioDocumentSnapshot::default() };
    let source = word::snapshot(&document, &mut Losses::default()).expect("exchange");
    let through_leaf = ::semio_framework_async::poll::resolve_ready(SemioDocumentFromDocx::deserialize(&source)).expect("deserialize");
    assert_eq!(through_leaf, word::document(&source, &mut Losses::default()).expect("exchange"));
}
