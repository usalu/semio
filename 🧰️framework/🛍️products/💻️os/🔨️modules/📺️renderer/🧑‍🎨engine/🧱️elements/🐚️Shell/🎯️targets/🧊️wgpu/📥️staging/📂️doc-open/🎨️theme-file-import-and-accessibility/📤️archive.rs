//! 📤️ The bounded, owner-bound document archive export.
use super::*;
use semio_renderer_wgpu_program_bridge::ProgramFault;
use std::sync::{Arc, atomic::{AtomicU8, Ordering}};

pub struct ArchiveExportOwner {
    pub plugin_id: String,
    pub app_id: String,
    pub instance: u32,
    pub package: Option<String>,
    pub component: Option<String>,
    pub filename: String,
    pub host_plugin_id: String,
    pub host_instance: u32,
}

/// 🏷️ The archive filename shared with the browser shell.
pub fn archive_export_filename(app: &str, millis: i64) -> String {
    let kind = app.strip_prefix("s.").and_then(|tail| tail.split_once('.')).and_then(|(_, tail)| tail.split_once('@')).map(|(kind, _)| kind.to_string()).unwrap_or_else(|| {
        let mut output = String::new();
        let mut separator = false;
        for c in app.chars() {
            if c.is_ascii_alphanumeric() {
                if separator && !output.is_empty() { output.push('-'); }
                separator = false;
                output.push(c);
            } else { separator = true; }
        }
        if output.is_empty() { "document".into() } else { output }
    });
    let seconds = millis.div_euclid(1000);
    let z = seconds.div_euclid(86400) + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = if month <= 2 { y + 1 } else { y };
    let clock = seconds.rem_euclid(86400);
    format!("{kind}-{year:04}{month:02}{day:02}T{:02}{:02}{:02}Z.semio-archive", clock / 3600, clock % 3600 / 60, clock % 60)
}

impl OpeningState {
    /// 📦️ Starts one cancellable read of the exact owning program's full archive.
    pub fn start_archive_export(&mut self, program: ProgramBridgeEntry, app: AppDefinition, instance: u32, host_plugin_id: String, host_instance: u32, label: String) -> bool {
        if self.document_opening.as_ref().is_some_and(ShellDocumentOpening::running) { return false; }
        #[cfg(not(target_arch = "wasm32"))]
        if self.native_media_save.is_some() { return false; }
        let owner = ArchiveExportOwner { plugin_id: program.plugin_id.clone(), app_id: app.id.clone(), instance, package: program.package_id.clone(), component: program.component_sha256.clone(), filename: archive_export_filename(&app.id, chrome_now_ms() as i64), host_plugin_id, host_instance };
        let cancel = CancelToken::root_now();
        let worker_cancel = cancel.clone();
        let progress = Arc::new(AtomicU8::new(0));
        let worker_progress = progress.clone();
        let pending = ShellDetached::spawn(async move {
            if worker_cancel.is_cancelled_now() { return Ok(ShellDocumentOpenAnswer::ArchiveExportReady(None)); }
            let archive = program.read_app_document_archive(instance).await?;
            if worker_cancel.is_cancelled_now() { return Ok(ShellDocumentOpenAnswer::ArchiveExportReady(None)); }
            worker_progress.store(50, Ordering::Release);
            let bytes = protocol::encode_document_archive_bytes(&archive).map_err(|error| ProgramFault::from(error.to_string()))?;
            if worker_cancel.is_cancelled_now() { return Ok(ShellDocumentOpenAnswer::ArchiveExportReady(None)); }
            worker_progress.store(80, Ordering::Release);
            Ok(ShellDocumentOpenAnswer::ArchiveExportReady(Some(bytes)))
        });
        let mut opening = ShellDocumentOpening::new(label, ShellDocumentOpenPhase::Instantiating, owner.plugin_id.clone(), owner.app_id.clone(), None, Some(pending));
        opening.cancel = Some(cancel);
        opening.native_transfer_progress = progress;
        opening.archive_export_owner = Some(owner);
        self.document_opening = Some(opening);
        true
    }

    /// 📤️ Presents the encoded archive after the frame pump validates its owner.
    pub fn deliver_archive_export(&mut self, mut opening: ShellDocumentOpening, bytes: Vec<u8>) {
        let filename = opening.archive_export_owner.as_ref().expect("archive owner").filename.clone();
        let cancel = opening.cancel.clone().expect("archive cancellation");
        opening.pending = Some(ShellDetached::spawn(async move {
            present_media_export_bytes_cancellable(filename, "application/vnd.semio.document-archive".into(), bytes, cancel).await.map(ShellDocumentOpenAnswer::ArchiveExportDelivered).map_err(ProgramFault::from)
        }));
        self.document_opening = Some(opening);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn archive_names_match_shared_vectors() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("🔣️archive-export.json")).unwrap();
        for row in rows.as_array().unwrap() {
            assert_eq!(archive_export_filename(row["app"].as_str().unwrap(), row["epoch"].as_i64().unwrap()), row["name"].as_str().unwrap());
        }
    }
}
