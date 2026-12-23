//! 🌊️ Edit identity over a forward operation list, hashed one operation at a time.
use semio_framework_value::{NativeEncodeControl, ToValue, ValueError, ValueRefusalKind};
use semio_os_vcs_entity_identity::NativeIdentityPreimage;

/// 🌊️ The `mint_edit_id` of the JSON array of `forwards`, with that array's byte length. Only one operation's text is held at a
/// time and none of it counts against the caller's ownership ceiling, so a command of any size is identified; the caller's
/// cancellation is observed while the text is hashed.
pub fn mint_list_edit_id<T: ToValue>(replica: u64, sequence: i32, forwards: &[T], control: &mut NativeEncodeControl<'_>) -> Result<(String, usize), ValueError> {
    control.scoped_stage(|control| {
        let mut preimage = NativeIdentityPreimage::new("edit", control)?;
        for part in [&replica.to_le_bytes()[..], &[0], &sequence.to_le_bytes(), &[0]] {
            preimage.write(part, control)?;
        }
        let mut length = 0usize;
        let mut write = |bytes: &[u8], control: &mut NativeEncodeControl<'_>| {
            length = length.checked_add(bytes.len()).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "identity preimage length overflow"))?;
            preimage.write(bytes, control)
        };
        write(b"[", control)?;
        for (index, forward) in forwards.iter().enumerate() {
            if index != 0 {
                write(b",", control)?;
            }
            write(semio_framework_pack_json::to_json_string(forward).as_bytes(), control)?;
        }
        write(b"]", control)?;
        Ok((preimage.finish(control)?, length))
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
