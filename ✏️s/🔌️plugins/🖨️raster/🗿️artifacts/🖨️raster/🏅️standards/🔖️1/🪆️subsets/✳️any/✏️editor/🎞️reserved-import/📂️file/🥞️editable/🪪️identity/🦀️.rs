//! 🪪️ Allocates owned Raster identity fields for the private Photoshop import.
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{retained_clone::retained_clone_grant_admits, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_s_artifact_raster_raster_model::{raster_id_bytes, write_raster_id};
use std::mem::size_of;

/// 🧾️ Describes one separately owned field in an editable Photoshop mutation.
#[derive(Clone, Copy)]
pub enum PsdFileIdentity<'a> {
    Layer,
    Image,
    Mask,
    Reference(&'a str),
}

/// 🏷️ Mints native Raster IDs and allocates their exact separately owned references.
#[derive(Default)]
pub struct PsdFileIdentityWork;

impl PsdFileIdentityWork {
    /// 📏️ Quotes the paid copy and backing for one identity before allocation.
    pub fn demand(identity: &PsdFileIdentity<'_>) -> RetirementDemand {
        let bytes = match identity {
            PsdFileIdentity::Layer => raster_id_bytes("layer").unwrap(),
            PsdFileIdentity::Image => raster_id_bytes("psd-image").unwrap(),
            PsdFileIdentity::Mask => raster_id_bytes("psd-mask").unwrap(),
            PsdFileIdentity::Reference(value) => value.len().min(64),
        };
        RetirementDemand {
            copy_bytes: size_of::<String>() + bytes,
            capacity_bytes: bytes, depth: 2, ..Default::default()
        }
    }

    /// ✍️ Fills one caller-owned slot when its paid construction turn is admitted.
    pub fn step(
        &mut self, identity: PsdFileIdentity<'_>, output: &mut Option<String>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if output.is_some() {
            return Ok(true);
        }
        let (prefix, reference) = match identity {
            PsdFileIdentity::Layer => (Some("layer"), None),
            PsdFileIdentity::Image => (Some("psd-image"), None),
            PsdFileIdentity::Mask => (Some("psd-mask"), None),
            PsdFileIdentity::Reference(value) if !value.is_empty() && value.len() <= 64 => (None, Some(value)),
            PsdFileIdentity::Reference(_) => return Err(ValueError::invariant("Photoshop identity reference is outside its bounds").into()),
        };
        let demand = Self::demand(&identity);
        let ceiling = cx.original_turn_ceiling().0;
        if ceiling.maximum_items == 0 || !retained_clone_grant_admits(ceiling, demand) {
            return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "PSD identifier exceeds the original grant").into());
        }
        let grant = cx.retained_grant();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || grant.maximum_items == 0
            || !retained_clone_grant_admits(grant, demand) {
            return Ok(false);
        }
        let Some((result, spent)) = cx.with_original_source_effect(grant, |_, effect| {
            if !effect.performed(1)? {
                return Ok::<_, ValueError>(RetainedCloneProgress::default());
            }
            let mut field = String::new();
            field.try_reserve_exact(demand.capacity_bytes)
                .map_err(|_| ValueError::invariant("Photoshop identity backing could not be allocated"))?;
            if let Some(prefix) = prefix {
                write_raster_id(prefix, &mut field).expect("exact funded Photoshop identity backing");
            } else if let Some(reference) = reference {
                field.push_str(reference);
            }
            let capacity = field.capacity();
            *effect.actual() = Some(capacity);
            *output = Some(field);
            Ok(RetainedCloneProgress {
                copied_items: 1, copied_bytes: demand.copy_bytes,
                retained_capacity_bytes: capacity, ..Default::default()
            })
        })? else { return Ok(false) };
        cx.consume_work(spent);
        cx.consume_retained(result?)?;
        Ok(output.is_some())
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
