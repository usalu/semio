//! ⚡️ Settles the io effects of a guest turn that has returned: `IoRun`, and `RegistryQuery` of kind `io-routes` or `io-identify`.

use super::*;
use semio_framework::kernel::{Effect, Event, RequestOutcome};

impl IoRouter {
    /// 📮️ The completion the requester is owed for `effect`, or `None` when it is not an io effect. The requester's turn has
    /// returned, so routes through its own hops run.
    pub async fn settle_effect(&self, effect: &Effect, drivers: PluginCallDrivers<'_>) -> Option<Event> {
        self.settle_effect_with(effect, |registration, kind, input| async move { call_plugin(&registration, kind, &input, drivers().map_err(PluginHostError::native_io)?).await }).await
    }

    /// 🔌️ [`IoRouter::settle_effect`] over any `call` that runs one cold job on a registered plugin.
    pub async fn settle_effect_with<F: std::future::Future<Output = Result<Vec<u8>, PluginHostError>>>(&self, effect: &Effect, call: impl FnMut(PluginRegistration, &'static str, Vec<u8>) -> F) -> Option<Event> {
        let (req, answer) = match effect {
            Effect::IoRun { req, source, target, payload } => (*req, self.run_io_with(None, source, target, payload.clone(), call).await),
            Effect::RegistryQuery { req, kind, filter } if kind == "io-routes" => (*req, match (field(filter, "source"), field(filter, "target")) {
                (Some(source), Some(target)) => self.io_routes(source, target).await,
                _ => Err(PluginHostError::Plugin("io-routes requires the string fields `source` and `target`".to_string())),
            }),
            Effect::RegistryQuery { req, kind, filter } if kind == "io-identify" => (*req, match filter.as_ref().and_then(|filter| filter.get("payload")).and_then(|payload| <Vec<u8> as semio_framework_value::FromValue>::from_value(payload.clone()).ok()) {
                Some(payload) => self.identify_with(None, payload, call).await,
                None => Err(PluginHostError::Plugin("io-identify requires the byte field `payload`".to_string())),
            }),
            _ => return None,
        };
        let result = match answer {
            Ok(bytes) => RequestOutcome::Ok(bytes),
            Err(error) => RequestOutcome::Err(semio_framework_diagnostic::encode_fault_bytes(&semio_framework::Fault::from(error.to_string()))),
        };
        Some(Event::Completed { req, result })
    }
}

fn field<'a>(filter: &'a Option<semio_framework::DslValue>, name: &str) -> Option<&'a str> {
    filter.as_ref()?.get(name)?.as_str()
}
