//! 🧵️ Owned SVG XML intake with an explicit, synchronous SVG binding handoff.
use semio_s_artifact_stdio_xml::schema::snapshot::XmlDocument;
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::{XmlCursorStep, XmlDocumentCursor};
use crate::schema::snapshot::SvgDocument;

/// 📈️ Source progress and actual work of one XML intake turn.
pub struct SvgXmlInputProgress { pub consumed: usize, pub total: usize, pub work: usize, pub ready: bool }

/// 📥️ Owns the source and keeps the parsed XML private until a separate bind is requested.
pub struct SvgXmlInput { cursor: XmlDocumentCursor, pending: Option<XmlDocument>, cancelled: bool, taken: bool, failure: Option<String> }
impl SvgXmlInput {
    /// 🌱️ Adopts the exact UTF-8 SVG source.
    pub fn new(text: String) -> Self { Self { cursor: XmlDocumentCursor::new(text), pending: None, cancelled: false, taken: false, failure: None } }
    /// ➡️ Advances only the XML parser; binding remains a separate whole-tree operation.
    pub fn advance(&mut self, budget: usize) -> Result<SvgXmlInputProgress, String> {
        if budget == 0 { return Err("SVG XML input requires a positive work budget".into()); }
        if self.cancelled { return Err("SVG XML input cancelled".into()); }
        if let Some(error) = &self.failure { return Err(error.clone()); }
        if self.taken || self.pending.is_some() { return Err("SVG XML input already completed".into()); }
        match self.cursor.advance(budget) {
            Ok(XmlCursorStep::More) => {},
            Ok(XmlCursorStep::Complete(document)) => self.pending = Some(document),
            Err(error) => { self.failure = Some(error.clone()); return Err(error); }
        }
        Ok(SvgXmlInputProgress { consumed: self.cursor.consumed(), total: self.cursor.total(), work: self.cursor.last_work(), ready: self.pending.is_some() })
    }
    /// 🛑️ Prevents any subsequent result from being published.
    pub fn cancel(&mut self) { self.cancelled = true; }
    /// 🧺️ Returns the owned source after cancellation.
    pub fn take_cancelled_source(&mut self) -> Result<String, String> {
        if !self.cancelled { return Err("SVG XML input is not cancelled".into()); }
        Ok(self.cursor.take_text())
    }
    /// 🎨️ Binds the completed XML tree to SVG in one synchronous operation.
    pub fn bind(&mut self) -> Result<SvgDocument, String> {
        if self.cancelled { return Err("SVG XML input cancelled".into()); }
        if let Some(error) = &self.failure { return Err(error.clone()); }
        let document = self.pending.take().ok_or("SVG XML input is not ready")?;
        self.taken = true;
        super::bind_svg_xml_document(document)
    }
}
