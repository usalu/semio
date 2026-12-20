use super::*;

/// 🧩️ Installs the packaged draw operator set once, the way the composition root offering pdf does before any evaluation.
fn installed() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        semio_os_flow::register_linked_flow_extension_installer("draw", semio_s_plugin_flow_draw::register);
        semio_os_flow::install_flow_extension_manifest("flow-extension-draw", &semio_s_plugin_flow_draw::extension_manifest_json()).expect("draw extension admission");
    });
}

/// 🔮️ lopdf (third-party, test-only) opens the bundled example's bytes as a one-page PDF 1.4.
#[test]
fn the_bundled_example_is_a_one_page_pdf_1_4() {
    installed();
    let pdf = serialize_bytes(&semio_s_artifact_procedural_2d_io_text::snapshot::default_snapshot()).expect("pdf");
    assert!(pdf.starts_with(b"%PDF-1.4"));
    let document = lopdf::Document::load_mem(&pdf).expect("independent PDF reader opens the page");
    assert_eq!(document.version, "1.4");
    assert_eq!(document.get_pages().len(), 1);
}

#[test]
fn the_declaration_carries_the_pdf_route() {
    let declaration = declaration().expect("generation2d declaration with its pdf route");
    assert!(declaration.definition().capabilities().any(|capability| capability.identity().as_str() == "s.procedural.generation2d.composer.pdf"));
    assert!(!semio_s_artifact_procedural_generation2d::definition().expect("base definition").capabilities().any(|capability| capability.identity().as_str() == "s.procedural.generation2d.composer.pdf"));
}
