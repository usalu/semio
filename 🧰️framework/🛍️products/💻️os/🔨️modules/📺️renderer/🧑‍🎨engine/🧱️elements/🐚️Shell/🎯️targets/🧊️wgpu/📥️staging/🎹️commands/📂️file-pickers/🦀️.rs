//! 📂️ The file, folder, theme, icon and input-file pickers of the shell.

use super::*;
use semio_framework_value::DslValue;
use semio_renderer_wgpu_shell_doc_open::icon_import_value;
use semio_renderer_wgpu_shell_doc_open::request_file_open;
use semio_renderer_wgpu_shell_prefs::PrefsState;
use semio_renderer_wgpu_shell_surfaces::FileOpenAnswer;
use semio_renderer_wgpu_shell_surfaces::OpenedFile;
use semio_renderer_wgpu_shell_surfaces::PickedImport;
use semio_renderer_wgpu_shell_surfaces::SettleState;
use semio_renderer_wgpu_shell_surfaces::ShellIoCompletion;
use semio_ui_declaration::layout::ActionDescriptor;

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

/// ⬆️ The parked theme-import picker, opened inside the gesture that asked for it — the same
/// user-activation rule `drain_gesture_bound_work` already honours for `pending_file_opens`.
#[cfg(target_arch = "wasm32")]
pub fn submit_theme_import_request(settle: &mut SettleState) {
    settle.submit_shell_io_future(async move {
        let opened = request_file_open(SHELL_THEME_IMPORT_ACCEPT, Some("text"), false, None).await;
        ShellIoCompletion::Actions(opened.into_iter().take(1).map(|file| ActionDescriptor { controller_id: "framework".into(), action: "applyImportedTheme".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "value": file.contents }) }).collect())
    });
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

/// 🖼️ The icon selector's Import button: opens the host's image picker (native dialog or the page's file input) and answers
/// the selector's change action with the picked file. In a browser the picker is parked for the gesture lane
/// (`drain_gesture_bound_work`), natively it runs as an I/O-lane future that settles as an action.
#[cfg_attr(not(target_arch = "wasm32"), expect(unused_variables, reason = "only the browser picker reads the preferences"))]
#[cfg_attr(target_arch = "wasm32", expect(unused_variables, reason = "only the native picker settles a watch"))]
pub async fn framework_import_icon_file(prefs: &mut PrefsState, settle: &mut SettleState, action: &ActionDescriptor) -> Result<(), String> {
    #[cfg(target_arch = "wasm32")]
    {
        prefs.pending_icon_import = Some((action.clone(), None));
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let import = action.clone();
        settle.submit_shell_io_future(async move {
            ShellIoCompletion::Actions(icon_import_answer(&import, request_file_open(semio_ui_declaration::ui::UiIconSelectNode::IMPORT_ACCEPT, Some("dataUrl"), false, None).await).into_iter().collect())
        });
    }
    Ok(())
}

/// 🖼️ The parked icon-import picker, opened inside the gesture that asked for it.
#[cfg(target_arch = "wasm32")]
pub fn submit_icon_import_request(settle: &mut SettleState, import: ActionDescriptor) {
    settle.submit_shell_io_future(async move {
        ShellIoCompletion::Actions(icon_import_answer(&import, request_file_open(semio_ui_declaration::ui::UiIconSelectNode::IMPORT_ACCEPT, Some("dataUrl"), false, None).await).into_iter().collect())
    });
}
//#endregion 🖼️IconImport

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod input_file_tests;

//#region 📎️InputFilePick
/// 🎯️ The embedded change action and scoped window of an input-file picker.
pub fn input_file_target(pick: &ActionDescriptor) -> Option<ActionDescriptor> {
    let args = pick.args.as_ref()?;
    let controller_id = args.get("controllerId")?.as_str().filter(|value| !value.is_empty())?.to_string();
    let action = args.get("action")?.as_str().filter(|value| !value.is_empty())?.to_string();
    let mut carried = match args.get("args") { Some(DslValue::Object(fields)) => fields.clone(), _ => Vec::new() };
    if let Some(window) = args.get("windowId") {
        carried.retain(|(key, _)| key != "windowId");
        carried.push(("windowId".into(), window.clone()));
    }
    Some(ActionDescriptor { controller_id, action, args: Some(DslValue::Object(carried)) })
}

/// 📥️ Binds a picker answer to the app instance that opened it.
pub fn input_file_import(pick: &ActionDescriptor, answer: FileOpenAnswer, owner: (String, u32)) -> Option<PickedImport> {
    use semio_framework_value::{DslValue, Number};
    let target = input_file_target(pick)?;
    let mut carried = match target.args { Some(DslValue::Object(fields)) => fields, _ => Vec::new() };
    let mut opened = Vec::new();
    if let Some(mut file) = answer.opened.into_iter().next() {
        let (media_type, payload) = file.contents.strip_prefix("data:").and_then(|data| data.split_once(";base64,"))?;
        let size = payload.len() / 4 * 3 - payload.bytes().rev().take_while(|byte| *byte == b'=').count();
        carried.push(("mediaType".to_string(), DslValue::String(media_type.to_string())));
        carried.push(("size".to_string(), DslValue::Number(Number::UInt(size as u64))));
        file.contents = payload.to_string();
        opened.push(file);
    }
    Some(PickedImport { owner, controller_id: target.controller_id, import_action: target.action, opened, args: Some(DslValue::Object(carried)), multiple: false, refusal: answer.refusal, #[cfg(not(target_arch = "wasm32"))] native_catalog: None })
}

async fn pick_input_file(pick: ActionDescriptor, owner: (String, u32)) -> ShellIoCompletion {
    let accept = pick.args.as_ref().and_then(|args| args.get("accept")).and_then(semio_framework_value::DslValue::as_str).unwrap_or_default();
    let max_bytes = pick.args.as_ref().and_then(|args| args.get("maxBytes")).and_then(semio_framework_value::DslValue::as_u64).and_then(|bytes| u32::try_from(bytes).ok()).unwrap_or(ui_contract::UI_INPUT_FILE_MAX_BYTES);
    let answer = semio_renderer_wgpu_shell_doc_open::request_file_open_answer(accept, Some("dataUrl"), false, Some(max_bytes)).await;
    match input_file_import(&pick, answer, owner) {
        Some(import) => ShellIoCompletion::Import(import),
        None => ShellIoCompletion::Actions(Vec::new()),
    }
}

/// 📎️ A `file` input's press: opens the host's file picker (native dialog or the page's file input) and imports the picked file into the input's change action. In a browser the picker is parked for the gesture lane (`drain_gesture_bound_work`), natively it runs as an I/O-lane future.
#[cfg_attr(not(target_arch = "wasm32"), expect(unused_variables, reason = "only the browser picker reads the preferences"))]
#[cfg_attr(target_arch = "wasm32", expect(unused_variables, reason = "only the native picker settles a watch"))]
pub async fn framework_pick_input_file(prefs: &mut PrefsState, settle: &mut SettleState, action: &ActionDescriptor, owner: (String, u32)) -> Result<(), String> {
    #[cfg(target_arch = "wasm32")]
    {
        prefs.pending_icon_import = Some((action.clone(), Some(owner)));
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        settle.submit_shell_io_future(pick_input_file(action.clone(), owner));
    }
    Ok(())
}

/// 📎️ The parked input-file picker, opened inside the gesture that asked for it.
#[cfg(target_arch = "wasm32")]
pub fn submit_input_file_request(settle: &mut SettleState, pick: ActionDescriptor, owner: (String, u32)) {
    settle.submit_shell_io_future(pick_input_file(pick, owner));
}
//#endregion 📎️InputFilePick

