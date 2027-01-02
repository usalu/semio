//! 📥 Submits a complete, bounded natural file to the fresh native program instance.
use super::NativeMediaDeclaration;
use super::super::{KernelClient, wasm_program_exchange::{app_frame_error_message, exchange, next_seq}};
use protocol::{AppCommand, AppFrame};
use semio_framework::NATURAL_FILE_PORT_ID;
use semio_framework_value::ToValue;
use semio_plugin::app::{MediaArtifactDescriptor, MediaWireFormat};

use semio_framework::kernel::COMMAND_MAXIMUM_BYTES;

pub async fn import_media(
    client: &KernelClient, instance: u32, declaration: &NativeMediaDeclaration, bytes: Vec<u8>,
) -> Result<(), String> {
    let sequence = next_seq();
    let command = import_command(sequence, declaration, bytes)?;
    let outcome = exchange(client, instance, vec![command]).await.map_err(|error| error.to_string())?;
    match super::driver::one_save_reply(outcome.frames, sequence, |fault, report| natural_import_error(fault, report).into())
        .map_err(|error| match error {
            super::driver::NativeMediaRequestFault::Exchange(fault) | super::driver::NativeMediaRequestFault::Answer(fault) => fault.to_string(),
        })? {
        AppFrame::Done { in_reply_to } if in_reply_to == sequence => Ok(()),
        _ => Err("Open File did not receive the exact import completion".into()),
    }
}

impl NativeMediaDeclaration {
    /// 📐 Reserves the exact descriptor and largest sequence before any file bytes are read.
    pub async fn natural_file_payload_limit(&self) -> Result<usize, String> {
        let empty = protocol::os_spr::encode_app_command(&natural_file_command(u64::MAX, self, Vec::new())).await
            .map_err(|fault| fault.describe())?;
        let length_bytes = (usize::BITS - COMMAND_MAXIMUM_BYTES.leading_zeros()).div_ceil(7) as usize;
        Ok(COMMAND_MAXIMUM_BYTES.saturating_sub(empty.byte_len() + length_bytes - 1))
    }
}

/// 🧾 Addresses a bounded natural file using its manifest-owned binary descriptor.
fn import_command(sequence: u64, declaration: &NativeMediaDeclaration, bytes: Vec<u8>) -> Result<AppCommand, String> {
    if !declaration.reference || bytes.is_empty() || bytes.len() > COMMAND_MAXIMUM_BYTES {
        return Err("Open File requires the declared natural binary format within its byte limit".into());
    }
    Ok(natural_file_command(sequence, declaration, bytes))
}

fn natural_file_command(sequence: u64, declaration: &NativeMediaDeclaration, bytes: Vec<u8>) -> AppCommand {
    let port = NATURAL_FILE_PORT_ID;
    let descriptor = MediaArtifactDescriptor {
        edge_id: None, port_id: Some(port.into()), kind_id: Some(declaration.format_kind.clone()),
        media_type: None, wire: MediaWireFormat::Binary { format_kind: declaration.format_kind.clone() }, blob_hash: None,
    };
    let descriptor = protocol::pack_rt::encode_wire_value(&descriptor.to_value());
    AppCommand::MediaIn { seq: sequence, port: port.into(), descriptor, data: bytes }
}

fn natural_import_error(fault: &[u8], report: &[u8]) -> String {
    let decoded = protocol::pack_rt::decode_wire_value(fault).ok()
        .and_then(|value| <semio_framework::Fault as semio_framework_value::FromValue>::from_value(value).ok());
    if let Some(fault) = decoded {
        if fault.code.0.starts_with("file-import.") && fault.message == fault.code.0 {
            return fault.code.0;
        }
    }
    app_frame_error_message(fault, report)
}

#[cfg(test)]
mod natural_import_error_tests {
    use super::*;

    #[test]
    fn only_matching_structured_file_import_codes_cross_as_tags() {
        let code = "file-import.ifc4x3.invalid-utf8";
        let tagged = semio_framework::Fault::new(semio_framework::FaultOrigin::App, code, code);
        let wire = protocol::pack_rt::encode_wire_value(&tagged.to_value());
        assert_eq!(natural_import_error(&wire, &[]), code);
        let ordinary = semio_framework::Fault::new(semio_framework::FaultOrigin::App, "other.fault", "ordinary detail");
        let wire = protocol::pack_rt::encode_wire_value(&ordinary.to_value());
        assert_eq!(natural_import_error(&wire, &[]), app_frame_error_message(&wire, &[]));
    }
}
