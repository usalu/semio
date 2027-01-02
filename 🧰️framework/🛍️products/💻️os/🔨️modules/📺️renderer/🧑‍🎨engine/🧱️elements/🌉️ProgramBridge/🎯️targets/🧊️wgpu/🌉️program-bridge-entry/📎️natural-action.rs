//! 📎️ Typed browser custody for one paged natural-source action.
use super::*;
use std::{cell::Cell, future::Future, pin::Pin};
use semio_framework::kernel::{NaturalSourceWireAction, NaturalSourceWireDeclaration};
use semio_framework_async::browser::future_to_promise;

/// 📖️ One bounded read or release from the page's picked-file custody.
type BrowserResult<T> = Pin<Box<dyn Future<Output = Result<T, String>>>>;

/// 📂️ A selected extent whose bytes remain in browser custody.
pub struct BrowserNaturalRange {
    pub size: u32,
    pub read: Box<dyn Fn(u32, u32) -> BrowserResult<Vec<u8>>>,
    pub release: Box<dyn Fn() -> BrowserResult<()>>,
}

/// 🎛️ Cancellation and progress owned by the originating shell operation.
pub struct BrowserNaturalControl {
    pub cancelled: Box<dyn Fn() -> bool>,
    pub progress: Box<dyn Fn(u32, Option<u32>)>,
    pub notice: Box<dyn Fn(Vec<u8>)>,
}

fn put(object: &js_sys::Object, key: &str, value: &JsValue) -> Result<(), String> {
    Reflect::set(object, &JsValue::from_str(key), value).map(|_| ()).map_err(|_| format!("natural-source.invalid-{key}"))
}

fn browser_error(error: &JsValue) -> String {
    let name = Reflect::get(error, &JsValue::from_str("name")).ok().and_then(|value| value.as_string()).unwrap_or_default();
    format!("{name}: {}", describe_js_rejection(error))
}

impl ProgramBridgeEntry {
    /// 🔎️ Checks the mounted generation exposes the paged-source door.
    pub fn supports_browser_natural_action(&self) -> bool {
        Reflect::get(self.js_bridge(), &JsValue::from_str("sendNaturalSourceAction")).is_ok_and(|value| value.is_function())
    }

    /// 📥️ Sends one selected extent through the mounted instance's typed paged-source door.
    pub async fn send_browser_natural_action(&self, instance: u32, declaration: NaturalSourceWireDeclaration, action: NaturalSourceWireAction, range: BrowserNaturalRange, control: BrowserNaturalControl) -> Result<(), String> {
        let declaration_js = js_sys::Object::new();
        put(&declaration_js, "formatKind", &JsValue::from_str(&declaration.format_kind))?;
        put(&declaration_js, "extension", &JsValue::from_str(&declaration.extension))?;
        put(&declaration_js, "mediaType", &JsValue::from_str(&declaration.media_type))?;
        put(&declaration_js, "binary", &JsValue::from_bool(declaration.binary))?;
        let action_js = js_sys::Object::new();
        put(&action_js, "id", &JsValue::from_str(&action.id))?;
        put(&action_js, "args", &js_sys::Uint8Array::from(action.args.as_slice()))?;
        let range_js = js_sys::Object::new();
        put(&range_js, "size", &JsValue::from_f64(f64::from(range.size)))?;
        let read = Rc::new(range.read);
        let read_closure = Closure::<dyn Fn(u32, u32) -> js_sys::Promise>::new(move |start, end| {
            let read = read.clone();
            future_to_promise(async move {
                read(start, end).await.map(|bytes| js_sys::Uint8Array::from(bytes.as_slice()).into()).map_err(|error| JsValue::from_str(&error))
            })
        });
        let release = Rc::new(range.release);
        let released = Rc::new(Cell::new(false));
        let release_fn = release.clone();
        let release_flag = released.clone();
        let release_closure = Closure::<dyn Fn() -> js_sys::Promise>::new(move || {
            let release = release_fn.clone();
            let release_flag = release_flag.clone();
            future_to_promise(async move {
                if !release_flag.get() {
                    release().await.map_err(|error| JsValue::from_str(&error))?;
                    release_flag.set(true);
                }
                Ok(JsValue::UNDEFINED)
            })
        });
        put(&range_js, "read", read_closure.as_ref())?;
        put(&range_js, "release", release_closure.as_ref())?;
        let cancelled = Closure::<dyn Fn() -> bool>::wrap(control.cancelled);
        let progress = Closure::<dyn Fn(u32, Option<u32>)>::wrap(control.progress);
        let notice = Closure::<dyn Fn(js_sys::Uint8Array)>::new(move |bytes: js_sys::Uint8Array| (control.notice)(bytes.to_vec()));
        let request = js_sys::Object::new();
        put(&request, "declaration", &declaration_js)?;
        put(&request, "action", &action_js)?;
        put(&request, "range", &range_js)?;
        put(&request, "cancelled", cancelled.as_ref())?;
        put(&request, "progress", progress.as_ref())?;
        put(&request, "notice", notice.as_ref())?;
        let args = Array::of2(&JsValue::from_f64(f64::from(instance)), &request);
        let result = async {
            let function = Reflect::get(self.js_bridge(), &JsValue::from_str("sendNaturalSourceAction"))
                .map_err(|error| browser_error(&error))?.dyn_into::<Function>().map_err(|_| "natural-source.owner-unavailable".to_string())?;
            let value = function.apply(&JsValue::NULL, &args).map_err(|error| browser_error(&error))?;
            let promise = value.dyn_into::<js_sys::Promise>().map_err(|_| "natural-source.invalid-answer".to_string())?;
            JsFuture::from(promise).await.map_err(|error| browser_error(&error))?;
            Ok(())
        }.await;
        let cleanup = if released.get() { Ok(()) } else { release().await };
        result.and(cleanup)
    }
}
