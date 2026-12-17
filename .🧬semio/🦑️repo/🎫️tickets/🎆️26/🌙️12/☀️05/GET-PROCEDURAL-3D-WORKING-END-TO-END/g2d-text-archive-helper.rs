/// 📦️ Optionally writes the mounted Generation2D Text document as an archive.
async fn write_text_archive_fixture(app: &mut Mounted) {
    if let Some(output) = std::env::var_os("SEMIO_G2D_TEXT_ARCHIVE_OUT") {
        let archive = PluginApp::document_archive(app).await.expect("export authored Text archive");
        let bytes = semio_os_kernel::os_spr::encode_document_archive_bytes(&archive).expect("encode authored Text archive");
        std::fs::write(output, bytes).expect("write authored Text archive");
    }
}
