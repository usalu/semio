#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum)]
#[value(tag = "kind", rename_all = "kebab-case")]
pub enum LayoutViewCommand {
    #[dsl(key = "setActivePage")]
    SetActivePage { page_id: String },
}

impl Default for LayoutViewCommand {
    fn default() -> Self { Self::SetActivePage { page_id: String::new() } }
}

impl LayoutViewCommand {
    fn action_id(&self) -> &'static str { VIEW_PAGE_TOOL }
}

impl protocol::OpBinary for LayoutViewCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = VIEW_PAGE_TOOLS;
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let ordinal = variants.iter().position(|(key, _)| *key == keyword).ok_or(protocol::ProtocolError::Malformed { what: "op variant", offset: 0, detail: "viewer page variant missing".into() })?;
        let spec = (variants[ordinal].1.ordinary)();
        let body = store::pack_rt::encode_record_body(&spec, &record, &store::PackEncodeOptions::default()).map_err(protocol::ProtocolError::from)?;
        let mut output = Vec::with_capacity(body.len() + 3);
        output.push(1);
        store::pack_rt::write_varint_u64(&mut output, ordinal as u64);
        output.extend_from_slice(&body);
        Ok(output)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let mut reader = store::pack_rt::ByteReader::new(bytes);
        if reader.read_u8()? != 1 { return Err(protocol::ProtocolError::Malformed { what: "op format", offset: 0, detail: "viewer page format".into() }); }
        let ordinal = reader.read_varint_u64()?;
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let (keyword, spec_fn) = variants.get(ordinal as usize).ok_or(protocol::ProtocolError::Malformed { what: "op variant", offset: 1, detail: "viewer page variant".into() })?;
        let spec = (spec_fn.ordinary)();
        let (record, _) = store::pack_rt::decode_record_body(&bytes[reader.position()..], &spec, &store::PackDecodeOptions::default()).map_err(protocol::ProtocolError::from)?;
        <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record).map_err(|error| protocol::ProtocolError::Malformed { what: "op record", offset: reader.position() as u64, detail: error.to_string() })
    }

}

fn viewer_page_command(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<LayoutViewCommand, Fault> {
    if action != VIEW_PAGE_TOOL { return Err(Fault::from("layout-viewer-unknown-command")); }
    let page_id = args.and_then(|args| args.get("pageId").or_else(|| args.get("value"))).and_then(semio_framework_value::DslValue::as_str).ok_or_else(|| Fault::from("layout-viewer-page-required"))?;
    Ok(LayoutViewCommand::SetActivePage { page_id: page_id.into() })
}

fn viewer_page<'a>(snapshot: &'a LayoutSnapshot, active: &str) -> Option<&'a semio_s_artifact_layout_layout_model::Page> {
    snapshot.pages.iter().find(|page| page.id == active).or_else(|| snapshot.pages.first())
}

fn viewer_page_emit(
    command: &LayoutViewCommand,
    snapshot: &LayoutSnapshot,
    view: Option<&semio_plugin::ViewModel>,
    window: Option<&semio_plugin::WindowConfigSnapshot>,
) -> Result<semio_plugin::Emit<LayoutMutation, NoConfigMutation, semio_plugin::NoDraftMutation>, Fault> {
    let LayoutViewCommand::SetActivePage { page_id } = command;
    if !snapshot.pages.iter().any(|page| page.id == *page_id) { return Err(Fault::from("layout-viewer-page-missing")); }
    let view = view.ok_or_else(|| Fault::from("layout-viewer-window-required"))?;
    let mut config = preview::config::from_snapshot(window);
    config.active_page_id = page_id.clone();
    let mutation = preview::config::addressed(view, config)?;
    Ok(semio_plugin::Emit { window_config_mutations: vec![mutation], ..Default::default() })
}
