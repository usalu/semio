//! 🔀️ `shell-actions` staging of `theme-file-import-and-accessibility`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

#[cfg(not(target_arch = "wasm32"))]
pub async fn pick_folder() -> Option<String> {
    ui_host::select_native_paths(ui_host::NativeFileDialogRequest::folder()).await.into_iter().next().map(|path| path.display().to_string())
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn pick_file_path() -> Option<String> {
    ui_host::select_native_paths(ui_host::NativeFileDialogRequest::open(["json"], false)).await.into_iter().next().map(|path| path.display().to_string())
}

#[cfg(target_arch = "wasm32")]
pub async fn pick_file_path() -> Option<String> {
    pick_native_path_from_host(serde_json::json!({ "op": "request-native-file-path", "accept": ".json,application/json" })).await
}

#[cfg(target_arch = "wasm32")]
pub async fn pick_folder() -> Option<String> {
    pick_native_path_from_host(serde_json::json!({ "op": "request-native-folder-path" })).await
}

//#region ⚖️MergePolicyAndThemeCommits

impl<'ctx> ActionsCtx<'ctx> {
    /// ⬆️ The parked theme-import picker, opened inside the gesture that asked for it — the same
    /// user-activation rule `drain_gesture_bound_work` already honours for `pending_file_opens`.
    #[cfg(target_arch = "wasm32")]
    pub fn submit_theme_import_request(&mut self) {
        self.settle.submit_shell_io_future(async move {
            let opened = request_file_open(SHELL_THEME_IMPORT_ACCEPT, Some("text"), false, None).await;
            ShellIoCompletion::Actions(opened.into_iter().take(1).map(|file| ActionDescriptor { controller_id: "framework".into(), action: "applyImportedTheme".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "value": file.contents }) }).collect())
        });
    }
}

//#endregion ⚖️MergePolicyAndThemeCommits

//#region 🖼️IconImport
/// 🖼️ The change action a picked image answers on: the picked file as React's `IconSelector.onPickFiles` stores it (an SVG as its
/// text, any other image as its data URL), merged over the authored args of the selector's own change action.
fn icon_import_answer(import: &ActionDescriptor, opened: Vec<OpenedFile>) -> Option<ActionDescriptor> {
    let file = opened.into_iter().next()?;
    let value = icon_import_value(&file.name, &file.contents)?;
    semio_ui_declaration::ui::UiIconSelectNode::imported_value_action(import, &value)
}

impl<'ctx> ActionsCtx<'ctx> {
    /// 🖼️ The icon selector's Import button: opens the host's image picker (native dialog or the page's file input) and answers
    /// the selector's change action with the picked file. In a browser the picker is parked for the gesture lane
    /// (`drain_gesture_bound_work`), natively it runs as an I/O-lane future that settles as an action.
    pub async fn framework_import_icon_file(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        #[cfg(target_arch = "wasm32")]
        {
            self.prefs.pending_icon_import = Some(action.clone());
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let import = action.clone();
            self.settle.submit_shell_io_future(async move {
                ShellIoCompletion::Actions(icon_import_answer(&import, request_file_open(semio_ui_declaration::ui::UiIconSelectNode::IMPORT_ACCEPT, Some("dataUrl"), false, None).await).into_iter().collect())
            });
        }
        Ok(())
    }

    /// 🖼️ The parked icon-import picker, opened inside the gesture that asked for it.
    #[cfg(target_arch = "wasm32")]
    pub fn submit_icon_import_request(&mut self, import: ActionDescriptor) {
        self.settle.submit_shell_io_future(async move {
            ShellIoCompletion::Actions(icon_import_answer(&import, request_file_open(semio_ui_declaration::ui::UiIconSelectNode::IMPORT_ACCEPT, Some("dataUrl"), false, None).await).into_iter().collect())
        });
    }
}
//#endregion 🖼️IconImport

//#region 📎️InputFilePick
/// 📎️ The picked file as the import its input's own change action receives: the base64 text of a `dataUrl` answer as the
/// chunked payload, `mediaType` and `size` beside the authored args — the file answer React's `InputView` sends. A refusal
/// (too large, unreadable) is carried along and told to the person; `None` when the pick names no action.
pub fn input_file_import(pick: &ActionDescriptor, answer: FileOpenAnswer) -> Option<PickedImport> {
    use semio_framework_value::{DslValue, Number};
    let args = pick.args.as_ref()?;
    let text = |key: &str| args.get(key).and_then(DslValue::as_str).map(str::to_string);
    let mut carried = match args.get("args") {
        Some(DslValue::Object(fields)) => fields.clone(),
        _ => Vec::new(),
    };
    let mut opened = Vec::new();
    if let Some(mut file) = answer.opened.into_iter().next() {
        let (media_type, payload) = file.contents.strip_prefix("data:").and_then(|data| data.split_once(";base64,"))?;
        let size = payload.len() / 4 * 3 - payload.bytes().rev().take_while(|byte| *byte == b'=').count();
        carried.push(("mediaType".to_string(), DslValue::String(media_type.to_string())));
        carried.push(("size".to_string(), DslValue::Number(Number::UInt(size as u64))));
        file.contents = payload.to_string();
        opened.push(file);
    }
    Some(PickedImport { controller_id: text("controllerId")?, import_action: text("action")?, opened, args: Some(DslValue::Object(carried)), multiple: false, refusal: answer.refusal })
}

async fn pick_input_file(pick: ActionDescriptor) -> ShellIoCompletion {
    let accept = pick.args.as_ref().and_then(|args| args.get("accept")).and_then(semio_framework_value::DslValue::as_str).unwrap_or_default();
    let max_bytes = pick.args.as_ref().and_then(|args| args.get("maxBytes")).and_then(semio_framework_value::DslValue::as_u64).and_then(|bytes| u32::try_from(bytes).ok()).unwrap_or(ui_contract::UI_INPUT_FILE_MAX_BYTES);
    let answer = semio_renderer_wgpu_shell_doc_open::request_file_open_answer(accept, Some("dataUrl"), false, Some(max_bytes)).await;
    match input_file_import(&pick, answer) {
        Some(import) => ShellIoCompletion::Import(import),
        None => ShellIoCompletion::Actions(Vec::new()),
    }
}

impl<'ctx> ActionsCtx<'ctx> {
    /// 📎️ A `file` input's press: opens the host's file picker (native dialog or the page's file input) and imports the picked file into the input's change action. In a browser the picker is parked for the gesture lane (`drain_gesture_bound_work`), natively it runs as an I/O-lane future.
    pub async fn framework_pick_input_file(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        #[cfg(target_arch = "wasm32")]
        {
            self.prefs.pending_icon_import = Some(action.clone());
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.settle.submit_shell_io_future(pick_input_file(action.clone()));
        }
        Ok(())
    }

    /// 📎️ The parked input-file picker, opened inside the gesture that asked for it.
    #[cfg(target_arch = "wasm32")]
    pub fn submit_input_file_request(&mut self, pick: ActionDescriptor) {
        self.settle.submit_shell_io_future(pick_input_file(pick));
    }
}
//#endregion 📎️InputFilePick

