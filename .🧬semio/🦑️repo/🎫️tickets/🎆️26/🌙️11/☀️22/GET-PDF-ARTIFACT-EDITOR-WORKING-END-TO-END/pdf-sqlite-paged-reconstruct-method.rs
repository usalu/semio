    /// 📥️ Reconstructs paged octets under the original decoder's capacity and cancellation checkpoints.
    pub fn try_from_slice_controlled(value: &[u8], control: &mut crate::NativeDecodeControl<'_>) -> Result<Self, ValueError> {
        if value.len() > N {
            return Err(ValueError::literal(crate::ValueRefusalKind::InvalidValue, "octet value exceeds paged capacity"));
        }
        control.scoped_stage(|control| {
            control.begin_stage(value.len())?;
            let mut output = Self::default();
            while output.len() < value.len() {
                while output.cold_free_slots() == 0 {
                    control.checkpoint()?;
                    let required = output.cold_reservation_bytes()?;
                    control.charge(required)?;
                    let (allocated, released) = output.cold_reserve_page(required)?;
                    if allocated == 0 && released == 0 && output.cold_free_slots() == 0 {
                        return Err(ValueError::literal(crate::ValueRefusalKind::InvariantViolated, "paged octet backing did not progress"));
                    }
                }
                let copied = output.cold_push_slice(&value[output.len()..]);
                if copied == 0 {
                    return Err(ValueError::literal(crate::ValueRefusalKind::InvariantViolated, "paged octets could not fill admitted backing"));
                }
                control.advance(copied)?;
            }
            Ok(output)
        })
    }
