//! 🏭️ Exported command and tool job macros of the norm app surface: the action to typed command bridge and the owned tool job factory every norm app declares. See [`super`].


//#region 🔖️Commands
/// 🌉️ Installs the `{action, args}` → typed-`Command` bridge every norm editor needs, for the eight
/// verbs all fifteen declare (`setSelectedCheckId`/`setField`/`insertItem`/`removeItem`/`applyRemedy`). A whole-document
/// replacement (`setSnapshot`) and an example load (`setActiveExample`) are not mutations: the shell's document load path and the
/// framework's catalogue route own them.
///
/// 🩹️ `ArtifactEditor::command_from_action`'s default refuses EVERY id — `app.command.unsupported:
/// action '…' is not a framework-reserved action (history/clipboard/revert/filter/noteShellCommand)`
/// — so an editor that does not override it has an Actions rail whose every row is inert, however
/// green its `--lib` tests are. Exactly ONE of the fifteen norm editors (🧱️din4108) carried the
/// bridge, hand-written; the other fourteen were dispatch-dead in every shell. Measured inside the
/// real `s` host on a spawned `norm-din16798` (ticket 26/09/18, S7 §4 / S8 §4.3): `setSnapshot
/// refused: dispatch-failed (user window=norm-10::norm-din16798-inputs)`, which S8 attributed to the
/// HOST's routing. It is not the host: the refusal text is this trait default's own, raised by the
/// guest, and the fix is the bridge each editor owes.
///
/// `$command` is the editor's aggregated command enum; `$decode` is that artifact's own
/// `decode_<variant>_snapshot_json`. The payload modules (`selected_check`,
/// `set_snapshot`) resolve at the CALL site, which every norm editor already imports.
#[macro_export]
macro_rules! norm_command_from_action {
    ($command:ident, text, $decode:path) => {
        /// 🌉️ Resolves the React/wgpu shells' `{action, args}` pair into this editor's typed command,
        /// for the two editors whose `setSnapshot` payload carries DSL TEXT rather than a decoded
        /// snapshot struct.
        fn retained_window_config_target<'a>(verb: &str, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, semio_plugin::Fault> {
            $crate::norm_window_config_target::<Self>(verb, view)
        }

        fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<semio_plugin::Fault>) -> Result<$command, semio_plugin::Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
            let args = args.as_ref();
            let refused = |message: String| semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("norm.editor.invalid-position"), message);
            match action {
                "setSelectedCheckId" => Ok($command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: $crate::selected_check_id_arg(args) })),
                "setField" => Ok($command::SetField(set_field::SetField {
                    path: $crate::path_arg(args),
                    value_json: $crate::value_arg_json(args),
                })),
                "insertItem" => Ok($command::InsertItem(insert_item::InsertItem {
                    path: $crate::path_arg(args),
                    index: $crate::index_arg(args, "index").map_err(refused)?,
                    value_json: {
                        let raw = $crate::value_arg_json(args);
                        if raw == "null" { None } else { Some(raw) }
                    },
                })),
                "removeItem" => Ok($command::RemoveItem(remove_item::RemoveItem {
                    path: $crate::path_arg(args),
                    index: $crate::index_arg(args, "index").map_err(refused)?,
                })),
                "applyRemedy" => Ok($command::ApplyRemedy(apply_remedy::ApplyRemedy {
                    check_id: $crate::check_id_arg(args),
                    remedy_index: $crate::index_arg(args, "remedyIndex").map_err(refused)?,
                })),
                other => Err(semio_plugin::Fault::new(
                    semio_plugin::FaultOrigin::App,
                    semio_plugin::FaultCode::new("norm.editor.unhandled-action"),
                    format!("action '{other}' is not one of this app's declared verbs (setSelectedCheckId/setField/insertItem/removeItem/applyRemedy)"),
                )),
            }
        }
    };
    ($command:ident, live, $decode:path $(, action = $extra:literal => $route:path)*) => {
        /// 🌉️ Resolves the React/wgpu shells' `{action, args}` pair into this editor's typed command.
        /// `setSnapshot` carries the whole compliance document, so its argument is that document's own
        /// camelCase JSON projection (exactly what the Inputs window renders).
        fn retained_window_config_target<'a>(verb: &str, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, semio_plugin::Fault> {
            $crate::norm_window_config_target::<Self>(verb, view)
        }

        fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<semio_plugin::Fault>) -> Result<$command, semio_plugin::Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
            let args = args.as_ref();
            let refused = |message: String| semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("norm.editor.invalid-position"), message);
            match action {
                "setSelectedCheckId" => Ok($command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: $crate::selected_check_id_arg(args) })),
                "setField" => Ok($command::SetField(set_field::SetField {
                    path: $crate::path_arg(args),
                    value_json: $crate::value_arg_json(args),
                })),
                "insertItem" => Ok($command::InsertItem(insert_item::InsertItem {
                    path: $crate::path_arg(args),
                    index: $crate::index_arg(args, "index").map_err(refused)?,
                    value_json: {
                        let raw = $crate::value_arg_json(args);
                        if raw == "null" { None } else { Some(raw) }
                    },
                })),
                "removeItem" => Ok($command::RemoveItem(remove_item::RemoveItem {
                    path: $crate::path_arg(args),
                    index: $crate::index_arg(args, "index").map_err(refused)?,
                })),
                "applyRemedy" => Ok($command::ApplyRemedy(apply_remedy::ApplyRemedy {
                    check_id: $crate::check_id_arg(args),
                    remedy_index: $crate::index_arg(args, "remedyIndex").map_err(refused)?,
                })),
                "exportInputs" => Ok($command::ExportInputs(export_inputs::ExportInputs { format: $crate::text_arg(args, "format") })),
                "exportReport" => Ok($command::ExportReport(export_report::ExportReport { format: $crate::text_arg(args, "format"), locale: $crate::text_arg(args, "locale") })),
                "requestImport" => Ok($command::RequestImport(request_import::RequestImport {})),
                "importFile" => Ok($command::ImportFile(import_file::ImportFile { name: $crate::text_arg(args, "name"), payload: $crate::text_arg(args, "payload") })),
                "setFields" => {
                    let writes = args.and_then(|value| value.get("writes")).cloned().or_else(|| $crate::bulk_writes_arg(args));
                    Ok($command::SetFields(set_fields::SetFields {
                        writes_json: $crate::value_arg_json(writes.map(|writes| semio_framework_value::DslValue::object(vec![("value".to_string(), writes)])).as_ref()),
                        gesture_json: $crate::gesture_json_arg(args),
                        insert_json: $crate::insert_json_arg(args, "placeSpec"),
                    }))
                }
                "previewRemedy" => Ok($command::PreviewRemedy(preview_remedy::PreviewRemedy {
                    check_id: $crate::check_id_arg(args),
                    remedy_index: $crate::index_arg(args, "remedyIndex").map_err(refused)?,
                    option_index: $crate::index_arg(args, "optionIndex").map_err(refused)?,
                    insert_json: $crate::insert_json_arg(args, "insertSpec"),
                })),
                "clearPreview" => Ok($command::ClearPreview(clear_preview::ClearPreview {})),
                "cancelEvaluation" => Ok($command::CancelEvaluation(cancel_evaluation::CancelEvaluation {})),
                "evaluateUnits" => Ok($command::EvaluateUnits($crate::EvaluateUnitsArguments::from_action(args)?)),
                "viewportAct" => Ok($command::ViewportAct(viewport_act::ViewportAct {
                    action: args.and_then(|value| value.get("action")).and_then(semio_framework_value::DslValue::as_str).unwrap_or_default().to_string(),
                    text: args.and_then(|value| value.get("text")).and_then(semio_framework_value::DslValue::as_str).map(str::to_string),
                    number: args.and_then(|value| value.get("number")).and_then(semio_framework_value::DslValue::as_f64),
                })),
                "copyEntities" => Ok($command::CopyEntities(copy_entities::CopyEntities {
                    collection: args.and_then(|value| value.get("collection")).and_then(semio_framework_value::DslValue::as_str).unwrap_or_default().to_string(),
                    ids_json: args.and_then(|value| value.get("ids")).map(semio_framework_pack_json::to_json_string).unwrap_or_else(|| "[]".to_string()),
                })),
                "duplicateEntities" => Ok($command::DuplicateEntities(duplicate_entities::DuplicateEntities {
                    collection: args.and_then(|value| value.get("collection")).and_then(semio_framework_value::DslValue::as_str).unwrap_or_default().to_string(),
                    ids_json: args.and_then(|value| value.get("ids")).map(semio_framework_pack_json::to_json_string).unwrap_or_else(|| "[]".to_string()),
                })),
                "pasteEntities" => Ok($command::PasteEntities(paste_entities::PasteEntities {
                    clip_json: args.and_then(|value| value.get("clip")).map(semio_framework_pack_json::to_json_string).unwrap_or_default(),
                    at: $crate::position_arg(args, "at").map_err(refused)?,
                })),
                "deleteEntities" => Ok($command::DeleteEntities(delete_entities::DeleteEntities {
                    collection: args.and_then(|value| value.get("collection")).and_then(semio_framework_value::DslValue::as_str).unwrap_or_default().to_string(),
                    ids_json: args.and_then(|value| value.get("ids")).map(semio_framework_pack_json::to_json_string).unwrap_or_else(|| "[]".to_string()),
                })),
                "moveEntity" => Ok($command::MoveEntity(move_entity::MoveEntity {
                    path: args.and_then(|value| value.get("path")).and_then(semio_framework_value::DslValue::as_str).unwrap_or_default().to_string(),
                    id: args.and_then(|value| value.get("id")).and_then(semio_framework_value::DslValue::as_str).unwrap_or_default().to_string(),
                    to: $crate::position_arg(args, "to").map_err(refused)?,
                    over: args.and_then(|value| value.get("over")).and_then(semio_framework_value::DslValue::as_str).map(str::to_string),
                    step: args.and_then(|value| value.get("step")).and_then(semio_framework_value::DslValue::as_f64),
                })),
                $($extra => $route(args),)*
                other => match $crate::view_act_of(other) {
                    Some((action, direction)) => Ok($command::ViewportAct(viewport_act::ViewportAct { action: action.to_string(), text: None, number: Some(direction) })),
                    None => match $crate::host_entity_call(other, &$crate::host_context()) {
                        Some(Ok((tool, tool_args))) => Self::command_from_action(tool, &mut Some(tool_args), original_fault),
                        Some(Err(message)) => Err(semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("norm.view.host-route"), message)),
                        None => Err(semio_plugin::Fault::new(
                            semio_plugin::FaultOrigin::App,
                            semio_plugin::FaultCode::new("norm.editor.unhandled-action"),
                            format!("action '{other}' is not one of this app's declared verbs (setSelectedCheckId/setField/insertItem/removeItem/applyRemedy/setFields/previewRemedy/clearPreview/cancelEvaluation/evaluateUnits/viewportAct/copyEntities/duplicateEntities/pasteEntities/moveEntity/deleteEntities/norm.shortcut.<step>)"),
                        )),
                    },
                },
            }
        }
    };
    ($command:ident, $decode:path) => {
        /// 🌉️ Resolves the React/wgpu shells' `{action, args}` pair into this editor's typed command.
        /// `setSnapshot` carries the whole compliance document, so its argument is that document's own
        /// camelCase JSON projection (exactly what the Inputs window renders).
        fn retained_window_config_target<'a>(verb: &str, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, semio_plugin::Fault> {
            $crate::norm_window_config_target::<Self>(verb, view)
        }

        fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<semio_plugin::Fault>) -> Result<$command, semio_plugin::Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
            let args = args.as_ref();
            let refused = |message: String| semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("norm.editor.invalid-position"), message);
            match action {
                "setSelectedCheckId" => Ok($command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: $crate::selected_check_id_arg(args) })),
                "setField" => Ok($command::SetField(set_field::SetField {
                    path: $crate::path_arg(args),
                    value_json: $crate::value_arg_json(args),
                })),
                "insertItem" => Ok($command::InsertItem(insert_item::InsertItem {
                    path: $crate::path_arg(args),
                    index: $crate::index_arg(args, "index").map_err(refused)?,
                    value_json: {
                        let raw = $crate::value_arg_json(args);
                        if raw == "null" { None } else { Some(raw) }
                    },
                })),
                "removeItem" => Ok($command::RemoveItem(remove_item::RemoveItem {
                    path: $crate::path_arg(args),
                    index: $crate::index_arg(args, "index").map_err(refused)?,
                })),
                "applyRemedy" => Ok($command::ApplyRemedy(apply_remedy::ApplyRemedy {
                    check_id: $crate::check_id_arg(args),
                    remedy_index: $crate::index_arg(args, "remedyIndex").map_err(refused)?,
                })),
                other => Err(semio_plugin::Fault::new(
                    semio_plugin::FaultOrigin::App,
                    semio_plugin::FaultCode::new("norm.editor.unhandled-action"),
                    format!("action '{other}' is not one of this app's declared verbs (setSelectedCheckId/setField/insertItem/removeItem/applyRemedy)"),
                )),
            }
        }
    };
}
//#endregion 🔖️Commands

//#region 🍽️ContextMenuOverride
/// 🍽️ Installs `ArtifactEditor::context_menu` for a norm editor: the menu a secondary click, the context-menu key or `Shift+F10` opens, answered by [`live_context_menu`](crate::live_context_menu). Place it inside the `impl ArtifactEditor` block next to `norm_command_from_action!`.
#[macro_export]
macro_rules! norm_context_menu {
    () => {
        fn context_menu(request: &semio_plugin::ContextMenuRequest, doc: &semio_plugin::ArtifactView<'_, Self::Snapshot>, _cfg: &semio_plugin::ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel, _registry: &semio_plugin::AppActionRegistry) -> Vec<semio_plugin::ContextMenuItemSpec> {
            $crate::live_context_menu::<Self>(request, doc.snapshot, view_state.locale == semio_ui_locale::Locale::De, &semio_s_plugin_norm_compliance::LiveRequest::painting(view_state.window_id.as_deref()))
        }
    };
}
//#endregion 🍽️ContextMenuOverride

//#region 🔌️EditorOverrides
/// 🏭️ Declares one norm app's concrete owned factory as a newtype over the shared generic
/// [`NormBoundedCommandJobFactory`], plus its `register_tool_job_factories` entry point. The newtype is
/// required, not decorative: `ArtifactBoundedFirstStepProof` joins the `factory:` literal against the
/// last `::` segment of `std::any::type_name`, which for a generic instantiation is the owner app's own
/// name followed by `>`. Every behavioural line still lives once, in the generic base this delegates to.
#[macro_export]
macro_rules! norm_owned_tool_job_factory {
    ($factory:ident, $app:ty) => {
        pub struct $factory($crate::NormBoundedCommandJobFactory<$app>);

        impl $factory {
            pub fn new(controller_id: &str) -> Self {
                Self($crate::NormBoundedCommandJobFactory::<$app>::new(controller_id))
            }

            pub fn register(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, semio_plugin::EditorApp<$app>>) -> Result<(), semio_plugin::Fault> {
                let controller = registry.controller_id().to_string();
                registry.register(Self::new(&controller))
            }
        }

        impl semio_framework::ToolJobFactory for $factory {
            type Payload = <$crate::NormBoundedCommandJobFactory<$app> as semio_framework::ToolJobFactory>::Payload;
            type Job = <$crate::NormBoundedCommandJobFactory<$app> as semio_framework::ToolJobFactory>::Job;

            fn keys(&self) -> &[semio_framework::ToolFactoryKey] {
                semio_framework::ToolJobFactory::keys(&self.0)
            }

            fn payload_schema_id(&self) -> &str {
                semio_framework::ToolJobFactory::payload_schema_id(&self.0)
            }

            fn classification(&self) -> semio_plugin::InteractiveJobClassification {
                semio_framework::ToolJobFactory::classification(&self.0)
            }

            fn execution_contract(&self) -> semio_framework::ToolExecutionContract {
                semio_framework::ToolJobFactory::execution_contract(&self.0)
            }

            fn admission_demands(&self, operation: &semio_framework_job::Operation, payload: &Self::Payload, input: Option<&semio_framework_action_bus::RetainedToolWireInput>, checkpoint: Option<&semio_framework_action_bus::RetainedToolWireInput>) -> Result<semio_framework_action_bus::ToolJobAdmissionDemand, semio_framework_value::ValueError> {
                semio_framework::ToolJobFactory::admission_demands(&self.0, operation, payload, input, checkpoint)
            }

            fn admit_job(&mut self, context: &mut semio_framework_job::StepContext<'_>, admission: &mut semio_framework_job::OriginalConstructionAdmission, operation: &semio_framework_job::Operation, payload: &mut Option<Box<Self::Payload>>, input: &mut Option<semio_framework_action_bus::RetainedToolWireInput>, checkpoint: &mut Option<semio_framework_action_bus::RetainedToolWireInput>, output: &mut Option<Box<Self::Job>>) -> Result<semio_framework_job::OriginalConstructionStatus, semio_framework_job::OriginalTurnFailure> {
                semio_framework::ToolJobFactory::admit_job(&mut self.0, context, admission, operation, payload, input, checkpoint, output)
            }
        }

        impl semio_plugin::ArtifactOwnedToolJobFactory for $factory {
            type Owner = semio_plugin::EditorApp<$app>;
            const TOOL_IDS: &'static [&'static str] = <$app as $crate::NormRetainedEditor>::TOOL_IDS;
            const DOCUMENT_SCHEMA: &'static str = <$app as semio_plugin::ArtifactEditor>::DOCUMENT_SCHEMA;
            const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = <$app as $crate::NormRetainedEditor>::PUBLICATION_CONTRACTS;
        }
    };
}
//#endregion 🔌️EditorOverrides
