fn command_id(command: &Self::Command) -> &'static str { command.action_id() }

fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
    if let Some(fault) = original_fault.take() { return Err(fault); }
    viewer_page_command(action, args.as_ref())
}

fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
    registry.register::<preview::config::ViewerPageOwner>()
}

fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, ViewerApp<Self>>) -> Result<(), Fault> {
    let controller = registry.controller_id().to_string();
    registry.register(ViewerPageFactory::new(&controller))
}

fn build_tool_job(
    request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<ViewerApp<Self>>>,
    output: &mut Option<semio_plugin::ErasedToolJob>,
    _construction: &mut semio_plugin::__job::OriginalConstructionAdmission,
    cx: &mut semio_plugin::__job::StepContext<'_>,
) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
    let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
    if !VIEW_PAGE_TOOLS.contains(&original.tool_id.as_str()) { return Ok(false); }
    if original.command.action_id() != original.tool_id { return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "viewer page command differs from its tool").into()); }
    semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, LayoutViewCommand::action_id, VIEW_PAGE_RAW_BYTES, 1, false, |_| BoundedArtifactCommandWork::new(VIEW_PAGE_TOOL, viewer_page_reduce, viewer_page_extent))
}

semio_plugin::bounded_first_step_tool_proofs! {
    owner: ViewerApp<LayoutViewer>,
    owner_file: "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs",
    controller: "s.layout.layout@1/*#viewer",
    artifact_schema: "layout.layout",
    factory: "ViewerPageFactory",
    factory_type: ViewerPageFactory,
    contract: ToolExecutionContract::bounded_first_step(8_192, 1, 1, 16_384, 7_500),
    tools: ["setActivePage"]
}

fn window_measures(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view: &semio_plugin::ViewModel) -> std::collections::HashMap<String, Vec<semio_plugin::WindowMeasure>> {
    let Some(id) = view.window_id.as_deref() else { return Default::default() };
    if !view.window_instances.iter().any(|window| window.id == id && window.window_kind_id == preview::WINDOW_KIND_ID) { return Default::default(); }
    let config = preview::config::current(cfg);
    let Some(page) = viewer_page(doc.snapshot, &config.active_page_id) else { return Default::default() };
    let items = doc.snapshot.pages.iter().map(|page| semio_plugin::MeasureSelectItem { id: format!("layout-page-{}",page.id), value: page.id.clone(), label: page.name.clone() }).collect();
    let label = match view.locale { semio_plugin::Locale::De => "Seite", semio_plugin::Locale::En => "Page" };
    let measure = semio_plugin::WindowMeasure::Select { id: "page".into(), label: Some(label.into()), value: page.id.clone(), items, on_change: semio_plugin::ActionDescriptor { controller_id: "s.layout.layout@1/*#viewer".into(), action: VIEW_PAGE_TOOL.into(), args: None } };
    std::collections::HashMap::from([(id.to_owned(), vec![measure])])
}
