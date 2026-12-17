//! 🧪 Borrowed cancellation scope through the retained closed-enum dispatch macro.
use semio_framework_dispatch_macros::{dyn_enum, dyn_enum_close};

pub struct Scope;
impl Scope { fn checkpoint(&self) -> Result<(), ()> { Ok(()) } }

#[dyn_enum]
pub trait Channel: Send {
    async fn exchange(&mut self, value: u32) -> Result<u32, ()>;
    async fn exchange_scoped(&mut self, value: u32, scope: &Scope) -> Result<u32, ()> {
        scope.checkpoint()?;
        let output = self.exchange(value).await?;
        scope.checkpoint()?;
        Ok(output)
    }
}

pub struct Endpoint;
impl Channel for Endpoint {
    async fn exchange(&mut self, value: u32) -> Result<u32, ()> { Ok(value) }
    async fn exchange_scoped(&mut self, value: u32, scope: &Scope) -> Result<u32, ()> {
        scope.checkpoint()?;
        self.exchange(value).await
    }
}

dyn_enum_close! { pub enum Channels: Channel { Endpoint(Endpoint) } }
