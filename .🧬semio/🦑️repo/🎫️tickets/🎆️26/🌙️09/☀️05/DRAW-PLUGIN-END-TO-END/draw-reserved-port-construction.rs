//! 🚪️ Constructs and exposes the image page port inside original job birth.
use std::sync::Arc;
use semio_framework_job::OriginalSourceTurnIdentity;
use semio_plugin_actor_host::requests::SharedRequestReceiver;
use super::exchange::PageExchange;

pub type DrawPagePort=PageExchange<SharedRequestReceiver>;
pub fn birth_bytes()->usize{semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<DrawPagePort>()}
pub fn initialize(turn:OriginalSourceTurnIdentity)->Arc<DrawPagePort>{Arc::new(DrawPagePort::new(turn))}
impl crate::ArtifactReservedHostPort for DrawPagePort{
 fn terminal_is_empty(&self)->bool{DrawPagePort::terminal_is_empty(self)}
 fn release_allocation_bytes(&self)->usize{birth_bytes()}
}
pub fn share(port:&Arc<DrawPagePort>)->Arc<dyn crate::ArtifactReservedHostPort>{port.clone()}
