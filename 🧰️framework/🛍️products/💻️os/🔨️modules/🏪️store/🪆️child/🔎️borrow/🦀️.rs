//! 🔎️ Borrows an exact typed child owner without retaining or copying it.

use std::{any::Any, sync::Arc};

pub(super) fn local_owner_ref<T: Any + Send + Sync>(owner: Option<&Arc<dyn Any + Send + Sync>>) -> Option<&T> {
    owner.and_then(|owner| owner.downcast_ref::<T>())
}
