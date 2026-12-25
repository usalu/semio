//! 🌐️ The browser exchange: the JS bridge answers guest calls and previews as JSON. See [`super`].

use super::{GatewayRefusal, PlatformGatewayExchange, refused_read};
use super::super::{ProgramBridgeEntry, call_js};
use js_sys::Array;
use semio_framework::kernel::PureCommandRequest;
use semio_framework_value::DslValue;
use serde_json::Value;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

impl PlatformGatewayExchange for ProgramBridgeEntry {
    async fn exchange_guest_call(&self, instance: u32, expected_artifact_id: &str, command: &Value, cancelled: impl Fn() -> bool + Clone + 'static) -> Result<Value, GatewayRefusal> {
        let probe = Closure::<dyn Fn() -> bool>::new(cancelled);
        let args = Array::new();
        args.push(&JsValue::from_f64(f64::from(instance)));
        args.push(&JsValue::from_str(expected_artifact_id));
        args.push(&JsValue::from_str(&command.to_string()));
        args.push(probe.as_ref().unchecked_ref());
        let answer = call_js(self.js_bridge(), "answerGuestCall", &args).await.map_err(refused_read)?;
        let frame = answer.as_string().ok_or_else(|| refused_read("the guest call reply is not a JSON string"))?;
        serde_json::from_str(&frame).map_err(refused_read)
    }

    async fn exchange_preview(&self, instance: u32, request: &PureCommandRequest) -> Result<Value, String> {
        let args = Array::new();
        args.push(&JsValue::from_f64(f64::from(instance)));
        args.push(&JsValue::from_str(&Value::from(semio_framework_value::ToValue::to_value(request)).to_string()));
        let answer = call_js(self.js_bridge(), "previewOutput", &args).await?;
        let output = answer.as_string().ok_or("the preview reply is not a JSON string")?;
        Ok(serde_json::json!({"output": serde_json::from_str::<Value>(&output).map_err(|error| error.to_string())?}))
    }

    async fn exchange_selection(&self, instance: u32, artifact_ref: &str, cancelled: impl Fn() -> bool + Clone + 'static) -> Result<DslValue, String> {
        let command = serde_json::json!({"version":1,"kind":"readLocalInteraction"});
        let frame = self.exchange_guest_call(instance, artifact_ref, &command, cancelled).await.map_err(|(_, message)| message)?;
        match frame.get("capture") {
            Some(capture) => Ok(DslValue::from(capture.clone())),
            None => Err(frame["message"].as_str().unwrap_or("the instance answered no selection — die Instanz hat keine Auswahl geliefert").to_string()),
        }
    }
}
