//! 📂️ Host file selection, bounded reading, and download for the WGPU shell.
use super::{FileOpenAnswer, FileOpenRefusal, OpenedFile};
use semio_framework_async::CancelToken;
#[cfg(target_arch = "wasm32")]
use semio_renderer_wgpu_host_base::host_io_call;
#[cfg(target_arch = "wasm32")]
use semio_renderer_wgpu_shell_async::debug_log;
use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_locale::Locale;

/// 📥️ Turns one picker answer into the actions a shell dispatches — one per
/// [`semio_framework::kernel::import_payload_chunks`] chunk of each file, in order, with the exact
/// argument envelope the effect contract owns.
///
/// ⚖️ The chunking and the envelope are the kernel's, never this shell's: this target used to send
/// `{json, payload}` in ONE unchunked invocation while React sent `{payload, name, chunk,
/// chunkCount}` per chunk, and a plugin could satisfy only one of them. An unchunked import also asks
/// the fixed guest heap for a contiguous block the size of the whole file
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
pub fn file_open_import_actions(controller_id: &str, import_action: &str, opened: Vec<OpenedFile>, multiple: bool, retained_args: Option<&semio_framework::DslValue>) -> Vec<ActionDescriptor> {
    let total = opened.len();
    let mut actions = Vec::new();
    for (index, file) in opened.into_iter().enumerate() {
        for chunk in semio_framework::kernel::import_payload_chunks(&file.contents) {
            let mut args = semio_framework::kernel::import_chunk_arguments(&file.name, &chunk, multiple.then_some((index, total)));
            if let (semio_framework::DslValue::Object(fields), Some(semio_framework::DslValue::Object(extra))) = (&mut args, retained_args) { for (name, value) in extra { if !fields.iter().any(|(key, _)| key == name) { fields.push((name.clone(), value.clone())); } } }
            actions.push(ActionDescriptor { controller_id: controller_id.to_string(), action: import_action.to_string(), args: Some(args) });
        }
    }
    actions
}

/// 🗣️ One document-transfer outcome a person is told about — React's `DOCUMENT_TRANSFER_NOTICE_LABELS_V1`, by its code
/// `shell.documentTransfer.<notice>`; `{file}` names the file and `{limit}` the refused extent.
pub fn import_transfer_notice(notice: &str, file: &str, maximum_bytes: Option<u32>, locale: Locale) -> String {
    let (en, de) = match notice {
        "import-cancelled" => ("Import of “{file}” cancelled.", "Import von „{file}“ abgebrochen."),
        "import-unconfirmed" => ("The outcome of importing “{file}” could not be confirmed.", "Das Ergebnis des Imports von „{file}“ konnte nicht bestätigt werden."),
        "import-size-limit" => ("“{file}” exceeds the {limit} limit for this import.", "„{file}“ überschreitet die Grenze von {limit} für diesen Import."),
        "import-svg-unsupported" => ("“{file}” uses SVG features this import cannot safely render. Use simple shapes without external resources.", "„{file}“ verwendet SVG-Funktionen, die dieser Import nicht sicher darstellen kann. Verwende einfache Formen ohne externe Ressourcen."),
        _ => ("“{file}” could not be opened as a document.", "„{file}“ konnte nicht als Dokument geöffnet werden."),
    };
    let limit = maximum_bytes.map(byte_limit_text).unwrap_or_default();
    match locale {
        Locale::En => en.replace("{limit}", &limit),
        Locale::De => de.replace("{limit}", &limit.replace('.', ",")),
    }
    .replace("{file}", file)
}

/// 📏️ A byte limit as told to a person, rounded down so it never promises more than is accepted (React's `byteLimitTextV1`).
pub fn byte_limit_text(bytes: u32) -> String {
    let bytes = u64::from(bytes);
    if bytes >= 1_048_576 {
        let tenths = bytes * 10 / 1_048_576;
        format!("{}.{} MiB", tenths / 10, tenths % 10)
    } else {
        format!("{} KiB", bytes / 1024)
    }
}

const PICKED_FILE_REFUSALS: &str = include_str!("../../../../../../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📂️picked-file-opening/🔣️.json");

/// 🗣️ The refusal notice of the shared picked-file vocabulary with `{file}` filled: the shell's own language when the vocabulary carries it, every language joined otherwise (React's `pickedFileRefusalTextV1`).
pub fn picked_file_refusal_text(reason: &str, file: &str, locale: Option<&str>) -> String {
    let vocabulary: serde_json::Value = serde_json::from_str(PICKED_FILE_REFUSALS).expect("picked-file refusal vocabulary");
    let row = &vocabulary["reasons"][reason];
    let own = locale.and_then(|locale| row[locale].as_str());
    let texts: Vec<&str> = own.map_or_else(|| ["en", "de"].iter().filter_map(|language| row[*language].as_str()).collect(), |text| vec![text]);
    texts.iter().map(|text| text.replace("{file}", file)).collect::<Vec<_>>().join(" | ")
}

/// 🩺️ The fault code carried on the refusal notice (React's `pickedFileRefusalCodeV1`).
pub fn picked_file_refusal_code(reason: &str) -> String {
    let vocabulary: serde_json::Value = serde_json::from_str(PICKED_FILE_REFUSALS).expect("picked-file refusal vocabulary");
    format!("{}{reason}", vocabulary["codePrefix"].as_str().unwrap_or_default())
}

/// 📤️ Opens a picker for a file nothing bounds (a theme, an icon); one entry per selected file, in selection order, empty on cancel or refusal.
pub async fn request_file_open(accept: &str, read_as: Option<&str>, multiple: bool, max_file_bytes: Option<u32>) -> Vec<OpenedFile> {
    request_file_open_answer(accept, read_as, multiple, max_file_bytes).await.opened
}

/// 📤️ Reads one picked file whole, refusing with `import-size-limit` before allocating when it is above `max_file_bytes` and with `import-failed` when it cannot be read.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_picked_file(path: &std::path::Path, max_file_bytes: Option<u32>) -> Result<Vec<u8>, &'static str> {
    use std::io::Read;
    let Some(limit) = max_file_bytes else { return std::fs::read(path).map_err(|_| "import-failed") };
    let file = std::fs::File::open(path).map_err(|_| "import-failed")?;
    let limit = u64::from(limit);
    if file.metadata().map_err(|_| "import-failed")?.len() > limit {
        return Err("import-size-limit");
    }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes).map_err(|_| "import-failed")?;
    if bytes.len() as u64 > limit { Err("import-size-limit") } else { Ok(bytes) }
}

#[cfg(not(target_arch = "wasm32"))]
fn read_native_bounded(mut reader: impl std::io::Read, maximum: Option<u32>, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, &'static str> {
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 64 * 1024];
    loop {
        if cancelled() { return Err("import-cancelled"); }
        let budget = maximum.map_or(chunk.len(), |maximum| (u64::from(maximum).saturating_sub(bytes.len() as u64) + 1).min(chunk.len() as u64) as usize);
        let count = match reader.read(&mut chunk[..budget]) {
            Ok(count) => count,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return Err("import-failed"),
        };
        if cancelled() { return Err("import-cancelled"); }
        if count == 0 { return Ok(bytes); }
        let length = bytes.len().checked_add(count).ok_or("import-size-limit")?;
        if maximum.is_some_and(|maximum| length as u64 > u64::from(maximum)) { return Err("import-size-limit"); }
        bytes.try_reserve(count).map_err(|_| "import-failed")?;
        bytes.extend_from_slice(&chunk[..count]);
    }
}

/// 🛡️ Reads only the selected path while its original pick remains live.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_picked_file_guarded(path: &std::path::Path, maximum: Option<u32>, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, &'static str> {
    if cancelled() { return Err("import-cancelled"); }
    let file = semio_renderer_wgpu_native_archive::native_regular_file::open_regular_read(path).map_err(|_| "import-failed")?;
    if cancelled() { return Err("import-cancelled"); }
    if let Some(maximum) = maximum {
        if file.metadata().map_err(|_| "import-failed")?.len() > u64::from(maximum) { return Err("import-size-limit"); }
    }
    read_native_bounded(file, maximum, cancelled)
}

/// 📤️ Opens the native file picker; one entry per selected file in selection order, or the refusal (`import-size-limit` for a file above `max_file_bytes`, `import-failed` for an unreadable one) that a person is told about.
#[cfg(not(target_arch = "wasm32"))]
pub async fn request_file_open_answer(accept: &str, read_as: Option<&str>, multiple: bool, max_file_bytes: Option<u32>) -> FileOpenAnswer {
    let (paths, extensions) = native_pick_paths(accept, multiple).await;
    read_file_open_answer(paths, extensions.first().map(String::as_str), read_as, max_file_bytes)
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn native_pick_paths(accept: &str, multiple: bool) -> (Vec<std::path::PathBuf>, Vec<String>) {
    let extensions: Vec<String> = accept.split(',').filter_map(|entry| entry.trim().strip_prefix('.').map(str::to_string)).collect();
    let paths = ui_host::select_native_paths(ui_host::NativeFileDialogRequest::open(extensions.clone(), multiple)).await;
    (paths, extensions)
}

#[cfg(not(target_arch = "wasm32"))]
fn encode_picked_base64(bytes: &[u8], cancelled: &dyn Fn() -> bool) -> Result<String, &'static str> {
    use semio_framework_io_base64::{base64_standard_encode_controlled, Base64Control, Base64ControlError};
    let mut progress = |_| !cancelled();
    let encoded = base64_standard_encode_controlled(bytes, &mut Base64Control { maximum_output_bytes: usize::MAX, progress: &mut progress })
        .map_err(|error| if error == Base64ControlError::Cancelled { "import-cancelled" } else { "import-failed" })?;
    if cancelled() { return Err("import-cancelled"); }
    Ok(encoded)
}

/// 📤️ Reads picked or dropped files; one entry per file in order, or the refusal a person is told about.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_file_open_answer(paths: Vec<std::path::PathBuf>, extension: Option<&str>, read_as: Option<&str>, max_file_bytes: Option<u32>) -> FileOpenAnswer {
    read_file_open_answer_guarded(paths, extension, read_as, max_file_bytes, &|| false)
}

/// 🛡️ Reads each selected file only while its picker witness remains live.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_file_open_answer_guarded(paths: Vec<std::path::PathBuf>, extension: Option<&str>, read_as: Option<&str>, max_file_bytes: Option<u32>, cancelled: &dyn Fn() -> bool) -> FileOpenAnswer {
    let mut answer = FileOpenAnswer::default();
    for path in paths {
        let name = path.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default();
        let refuse = |notice: &'static str| FileOpenRefusal { notice, file: name.clone(), maximum_bytes: max_file_bytes };
        let bytes = match read_picked_file_guarded(&path, max_file_bytes, cancelled) {
            Ok(bytes) => bytes,
            Err(notice) => {
                answer.opened.clear();
                answer.refusal = Some(refuse(notice));
                break;
            }
        };
        if read_as == Some("dataUrl") {
            let mime = if max_file_bytes.is_some() {
                "application/octet-stream".into()
            } else {
                extension.map(|ext| format!("application/{ext}")).unwrap_or_else(|| "application/octet-stream".into())
            };
            let encoded = match encode_picked_base64(&bytes, cancelled) {
                Ok(encoded) => encoded,
                Err(notice) => {
                    answer.opened.clear();
                    answer.refusal = Some(refuse(notice));
                    break;
                }
            };
            let contents = format!("data:{mime};base64,{encoded}");
            if cancelled() {
                answer.opened.clear();
                answer.refusal = Some(refuse("import-cancelled"));
                break;
            }
            answer.opened.push(OpenedFile { name, contents });
        } else if let Ok(contents) = String::from_utf8(bytes) {
            answer.opened.push(OpenedFile { name, contents });
        } else {
            answer.opened.clear();
            answer.refusal = Some(refuse("import-failed"));
            break;
        }
    }
    answer
}

/// 📤️ Opens the browser file picker through the page-owned door; one entry per selected file in selection order, EMPTY on cancel, or the refusal the page names (`{"refusal":{"notice","file"}}`) for a file above `max_file_bytes`; any other failure is an `import-failed` refusal, never a silent cancel.
#[cfg(target_arch = "wasm32")]
pub async fn request_file_open_answer(accept: &str, read_as: Option<&str>, multiple: bool, max_file_bytes: Option<u32>) -> FileOpenAnswer {
    request_file_open_answer_with_vector(accept, read_as, multiple, max_file_bytes, None).await
}

/// 🖋️ Opens an action-scoped vector-picture picker through the same page door.
#[cfg(target_arch = "wasm32")]
pub async fn request_file_open_answer_with_vector(accept: &str, read_as: Option<&str>, multiple: bool, max_file_bytes: Option<u32>, vector_picture_maximum_pixels: Option<u32>) -> FileOpenAnswer {
    file_open_answer(serde_json::json!({ "op": "request-file-open", "accept": accept, "readAs": read_as, "multiple": multiple, "maxFileBytes": max_file_bytes, "vectorPictureMaxPixels": vector_picture_maximum_pixels }), accept).await
}

/// 📤️ Selects browser files during the gesture while leaving their bytes unread.
#[cfg(target_arch = "wasm32")]
pub async fn select_held_files(accept: &str, multiple: bool) -> Result<Vec<(u32, String)>, String> {
    #[derive(serde::Deserialize)]
    struct Held { token: u32, name: String }
    let answer = host_io_call(&serde_json::json!({ "op": "select-held-files", "accept": accept, "multiple": multiple }).to_string(), None).await?;
    let files: Vec<Held> = serde_json::from_str(&answer).map_err(|error| error.to_string())?;
    Ok(files.into_iter().map(|file| (file.token, file.name)).collect())
}

/// 🛬️ Reads a dropped file the page holds, with the answers of the picker; the page lets go of the file.
#[cfg(target_arch = "wasm32")]
pub async fn read_dropped_file_answer(token: u32, name: &str, accept: &str, read_as: &str, max_file_bytes: u32, vector_picture_maximum_pixels: Option<u32>) -> FileOpenAnswer {
    file_open_answer(serde_json::json!({ "op": "import-held-file", "token": token, "accept": accept, "readAs": read_as, "maxFileBytes": max_file_bytes, "vectorPictureMaxPixels": vector_picture_maximum_pixels }), name).await
}

#[cfg(target_arch = "wasm32")]
async fn file_open_answer(request: serde_json::Value, subject: &str) -> FileOpenAnswer {
    let failed = |reason: String| {
        debug_log(&format!("[TRACE] wgpu-shell file open refused: {reason}"));
        FileOpenAnswer { opened: Vec::new(), refusal: Some(FileOpenRefusal { notice: "import-failed", file: subject.to_string(), maximum_bytes: None }) }
    };
    let answer = match host_io_call(&request.to_string(), None).await {
        Ok(answer) => answer,
        Err(error) => return failed(error.to_string()),
    };
    parse_file_open_answer(&answer).unwrap_or_else(|error| failed(error))
}

/// 📤️ Reads the page door's answer: a list of picked files, or one refusal naming its notice code and file.
pub fn parse_file_open_answer(answer: &str) -> Result<FileOpenAnswer, String> {
    #[derive(serde::Deserialize)]
    struct PickedFile {
        name: String,
        contents: String,
    }
    #[derive(serde::Deserialize)]
    struct Refusal {
        notice: String,
        file: String,
        #[serde(rename = "maximumBytes", default)]
        maximum_bytes: Option<u32>,
    }
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum Answer {
        Picked(Vec<PickedFile>),
        Refused { refusal: Refusal },
    }
    match serde_json::from_str::<Answer>(answer).map_err(|error| error.to_string())? {
        Answer::Picked(files) => Ok(FileOpenAnswer { opened: files.into_iter().map(|file| OpenedFile { name: file.name, contents: file.contents }).collect(), refusal: None }),
        Answer::Refused { refusal } => {
            let notice = match refusal.notice.as_str() { "import-size-limit" => "import-size-limit", "import-svg-unsupported" => "import-svg-unsupported", _ => "import-failed" };
            Ok(FileOpenAnswer { opened: Vec::new(), refusal: Some(FileOpenRefusal { notice, file: refusal.file, maximum_bytes: refusal.maximum_bytes }) })
        }
    }
}

//#endregion 📤️FileOpenImport

#[cfg(target_arch = "wasm32")]
pub async fn present_media_export_bytes_cancellable(filename: String, mime_type: String, bytes: Vec<u8>, cancel: CancelToken) -> Result<bool, String> {
    if cancel.is_cancelled_now() { return Ok(false); }
    let request = serde_json::json!({ "op": "download-media-export", "filename": filename, "mimeType": mime_type }).to_string();
    host_io_call(&request, Some(&bytes)).await.map(|_| true)
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn present_media_export_bytes_cancellable(filename: String, mime_type: String, bytes: Vec<u8>, cancel: CancelToken) -> Result<bool, String> {
    if cancel.is_cancelled_now() { return Ok(false); }
    let extension = std::path::Path::new(&filename).extension().and_then(|value| value.to_str()).unwrap_or_else(|| mime_type.rsplit_once('/').map(|(_, value)| value).unwrap_or("dat"));
    let Some(path) = ui_host::select_native_paths(ui_host::NativeFileDialogRequest::save(&filename, [extension])).await.into_iter().next() else { return Ok(false) };
    if cancel.is_cancelled_now() { return Ok(false); }
    std::fs::write(path, bytes).map_err(|error| error.to_string())?;
    Ok(true)
}

/// 💾️ Hands one small text file to the host's save door (native save dialog, browser download); `false` when the user
/// cancelled or the host refused, which the delegations pane reports as its "could not save" ending.
pub async fn save_text_file(filename: String, mime_type: &str, contents: String) -> bool {
    present_media_export_bytes_cancellable(filename, mime_type.to_string(), contents.into_bytes(), CancelToken::root_now()).await.unwrap_or(false)
}

/// 🔌️ Posts one MCP credential install request to the page's loopback route (`endpoint`) and answers the HTTP status and body
/// (`None` status = the page never answered). A native shell has no loopback host, so it answers the route's own 404 and the
/// block ends `unavailable`, exactly as React's static deployment does.
#[cfg(target_arch = "wasm32")]
pub async fn post_agent_credential_install(endpoint: &str, body: String) -> (Option<u16>, String) {
    let request = serde_json::json!({ "op": "directory-http", "method": "POST", "url": endpoint, "timeoutMs": 5_000, "body": body }).to_string();
    let Ok(answer) = host_io_call(&request, None).await else { return (None, String::new()) };
    let value: serde_json::Value = serde_json::from_str(&answer).unwrap_or_default();
    (value["status"].as_u64().and_then(|status| u16::try_from(status).ok()), value["body"].as_str().unwrap_or_default().to_string())
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn post_agent_credential_install(_endpoint: &str, _body: String) -> (Option<u16>, String) {
    (Some(404), String::new())
}

/// 📋️ Hands text to the page's clipboard door; `false` when the host has none (native) or refused, which leaves the press inert.
#[cfg(target_arch = "wasm32")]
pub async fn write_clipboard_text(text: &str) -> bool {
    host_io_call(&serde_json::json!({ "op": "write-clipboard", "text": text }).to_string(), None).await.is_ok()
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn write_clipboard_text(_text: &str) -> bool {
    false
}

/// 🔗️ Hands an accepted address to the page, which opens it in a new tab; `false` when the page refused it.
#[cfg(target_arch = "wasm32")]
pub async fn open_external_link_in_page(address: &str) -> bool {
    host_io_call(&serde_json::json!({ "op": "open-external-url", "url": address }).to_string(), None).await.is_ok()
}

/// 🖼️ What an icon selector stores for one picked image (React's `onPickFiles`): an SVG as its trimmed text, any other
/// image as its trimmed `data:image/<type>;base64,` URL. `None` for a file that is neither an accepted image nor readable.
pub fn icon_import_value(name: &str, data_url: &str) -> Option<String> {
    let payload = data_url.split_once(',')?.1;
    let extension = name.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase())?;
    if extension == "svg" {
        let bytes = semio_framework_io_base64::base64_standard_decode(payload).ok()?;
        return Some(String::from_utf8(bytes).ok()?.trim().to_string());
    }
    let mime = match extension.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        _ => return None,
    };
    Some(format!("data:{mime};base64,{payload}").trim().to_string())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod native_guarded_read_tests {
    use super::*;
    use std::{cell::Cell, io::Cursor};

    #[test]
    fn guarded_encoding_obeys_neutral_vectors_and_revocation() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️native-guarded-encoding.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let text = case["text"].as_str().unwrap();
            assert_eq!(encode_picked_base64(text.as_bytes(), &|| false).unwrap(), case["base64"].as_str().unwrap());
        }
        let bytes = vec![37; fixture["largeBytes"].as_u64().unwrap() as usize];
        let calls = Cell::new(0);
        let cancelled = || { calls.set(calls.get() + 1); calls.get() > fixture["cancelAfterChecks"].as_u64().unwrap() as usize };
        assert_eq!(encode_picked_base64(&bytes, &cancelled).unwrap_err(), "import-cancelled");
        assert_eq!(calls.get(), 3);
        let calls = Cell::new(0);
        let cancelled = || { calls.set(calls.get() + 1); calls.get() == 3 };
        assert_eq!(encode_picked_base64(b"f", &cancelled).unwrap_err(), "import-cancelled");
    }

    #[test]
    fn bounded_reads_obey_neutral_size_and_revocation_cases() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️native-guarded-read.json")).unwrap();
        let data = vec![37; fixture["bytes"].as_u64().unwrap() as usize];
        let exact = fixture["bytes"].as_u64().unwrap() as u32;
        assert_eq!(read_native_bounded(Cursor::new(&data), Some(exact), &|| false).unwrap(), data);
        assert_eq!(read_native_bounded(Cursor::new(&data), Some(exact - 1), &|| false).unwrap_err(), "import-size-limit");
        let calls = Cell::new(0);
        let cancelled = || { calls.set(calls.get() + 1); calls.get() > fixture["cancelAfterChecks"].as_u64().unwrap() as usize };
        assert_eq!(read_native_bounded(Cursor::new(&data), Some(exact), &cancelled).unwrap_err(), "import-cancelled");
    }
}
