//! 🧩 Native and MCP hosts receive their defining caller's installed inventory.
pub use semio_os_kernel::os_directory::client::InstalledServiceContributionV1;

fn identify_ifc(head: &[u8]) -> Option<&'static str> {
    let text = match std::str::from_utf8(head) {
        Ok(text) => text,
        Err(error) => std::str::from_utf8(&head[..error.valid_up_to()]).ok()?,
    };
    let (header, _) = semio_s_artifact_stdio_contract_part21::parse_part21_header_prefix(text).ok()?;
    match header.single_schema_identifier()? {
        "IFC2X3" => Some("s.stdio.ifc@2x3/*"),
        "IFC4" => Some("s.stdio.ifc@4/*"),
        "IFC4X3_ADD2" => Some("s.stdio.ifc@4x3/*"),
        _ => None,
    }
}

static NATIVE_FILE_PROBES: [semio_os_io::NativePickedFileProbe; 2] = [
    semio_os_io::NativePickedFileProbe::new(".ifc", semio_s_artifact_stdio_contract_part21::PART21_HEADER_PROBE_BYTES, identify_ifc),
    semio_os_io::NativePickedFileProbe::single_file_zip(".ifczip", ".ifc", 256 * 1024 * 1024, semio_s_artifact_stdio_contract_part21::PART21_HEADER_PROBE_BYTES, identify_ifc),
];

/// 🖥 Runs the native host with exactly the supplied installed services.
pub fn run_native_v1(services: Vec<InstalledServiceContributionV1>) {
    semio_os_io::install_native_picked_file_probes(&NATIVE_FILE_PROBES).expect("S native file probes refused");
    semio_renderer_wgpu::run_native_entrypoint(services,semio_os_kernel::native_catalog::read_native_catalog_v1(include_str!("../🧩️catalog/🤖️generated/🦀️catalog.json")).expect("Published S native catalog refused"));
}

/// 🌉 Runs the MCP host with exactly the supplied service and credential protocols.
pub fn run_mcp_v1(services: Vec<semio_os_mcp::inference::RemoteInferenceProtocolV1>, credentials: Vec<semio_os_mcp::agent_credential::CredentialExchangeProtocolV1>) {
    semio_os_kernel::native_catalog::install_native_catalog_v1(semio_os_kernel::native_catalog::read_native_catalog_v1(include_str!("../🧩️catalog/🤖️generated/🦀️catalog.json")).expect("Published S MCP catalog refused")).expect("S MCP catalog was already installed");
    semio_os_mcp::run_mcp_entrypoint(services, credentials);
}

#[cfg(test)]
mod native_file_probe_tests {
    use super::*;

    fn header(schema: &str) -> String {
        format!("ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('','',(''),(''),'','','');FILE_SCHEMA(({schema}));ENDSEC;")
    }

    #[test]
    fn identifies_only_exact_single_supported_schema() {
        for (schema, expected) in [("'IFC2X3'", Some("s.stdio.ifc@2x3/*")), ("'IFC4'", Some("s.stdio.ifc@4/*")), ("'IFC4X3_ADD2'", Some("s.stdio.ifc@4x3/*")), ("'IFC4X3'", None), ("'IFC4','IFC2X3'", None)] {
            assert_eq!(identify_ifc(header(schema).as_bytes()), expected);
        }
        assert_eq!(identify_ifc(b"/* 'IFC4' */ malformed"), None);
        let decoy = header("'IFC4'").replace("HEADER;", "HEADER;/* 'IFC2X3' */");
        assert_eq!(identify_ifc(decoy.as_bytes()), Some("s.stdio.ifc@4/*"));
        assert_eq!(NATIVE_FILE_PROBES[0].identify(&vec![0; NATIVE_FILE_PROBES[0].head_bytes() + 1]), None);
    }
}
