use semio_framework_value::retirement::RetireOwned;
use super::{XmlCursorStep, XmlDocumentCursor};

#[test]
fn cursor_owners_expose_controlled_retirement() {
    assert!(XmlDocumentCursor::controlled_retirement_supported());
    for source in ["", "<svg><g>λ", "<svg><g>λ</svg>", "<svg/>"] {
        let mut cursor = XmlDocumentCursor::new(source.into());
        for _ in 0..128 {
            match cursor.advance(1) {
                Ok(XmlCursorStep::More) => {}
                Ok(XmlCursorStep::Complete(_)) | Err(_) => break,
            }
        }
        assert!(cursor.retirement_ready());
    }
}
