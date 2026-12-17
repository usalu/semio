#[allow(dead_code)]
fn existing_input_and_cursor_api_remains_callable() {
    use component::xml_input::{SvgTreeBinding, SvgXmlInput, SvgXmlInputProgress};
    use schema::snapshot::{SvgDocument, XmlDocument, XmlNode};
    use xml_cursor_real::codec::document_cursor::{XmlCursorStep, XmlDocumentCursor};
    let _: fn(String) -> SvgXmlInput = SvgXmlInput::new;
    let _: fn(&mut SvgXmlInput, usize) -> Result<SvgXmlInputProgress, String> = SvgXmlInput::advance;
    let _: fn(&mut SvgXmlInput) = SvgXmlInput::cancel;
    let _: fn(&mut SvgXmlInput) -> Result<String, String> = SvgXmlInput::take_cancelled_source;
    let _: fn(&mut SvgXmlInput) -> Result<(), String> = SvgXmlInput::begin_binding;
    let _: fn(&mut SvgXmlInput, usize) -> Result<bool, String> = SvgXmlInput::advance_binding;
    let _: fn(&mut SvgXmlInput) -> Result<SvgDocument, String> = SvgXmlInput::take_bound;
    let _: fn(&mut SvgXmlInput) -> Result<SvgDocument, String> = SvgXmlInput::bind;
    let _: fn(XmlDocument) -> SvgTreeBinding = SvgTreeBinding::new;
    let _: fn(&mut SvgTreeBinding, usize) -> Result<bool, String> = SvgTreeBinding::advance;
    let _: fn(&mut SvgTreeBinding) -> Result<SvgDocument, String> = SvgTreeBinding::take;
    let _: fn(String) -> XmlDocumentCursor = XmlDocumentCursor::new;
    let _: fn(&mut XmlDocumentCursor, usize) -> Result<XmlCursorStep, String> = XmlDocumentCursor::advance;
    let _: fn(&mut XmlDocumentCursor) -> Option<XmlNode> = XmlDocumentCursor::take_partial;
    let _: fn(&mut XmlDocumentCursor) -> String = XmlDocumentCursor::take_text;
    let _: fn(&XmlDocumentCursor) -> usize = XmlDocumentCursor::consumed;
    let _: fn(&XmlDocumentCursor) -> usize = XmlDocumentCursor::total;
    let _: fn(&XmlDocumentCursor) -> usize = XmlDocumentCursor::last_work;
    let _: fn(&mut SvgXmlInput, usize, &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> = SvgXmlInput::reserve_initial_xml_stack;
    let _: fn(&mut SvgXmlInput, bool, &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(component::xml_input::SvgFundedInputTurn, semio_framework_value::RetainedCloneProgress), component::xml_input::XmlTagCaptureError> = SvgXmlInput::advance_funded_input;
    let _: fn(&mut SvgXmlInput, &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> = SvgXmlInput::begin_funded_binding;

}
