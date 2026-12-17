//! 🛂️ Candidate raw admission guard; it does not mint privileged requests.
use semio_framework::kernel::Effect;
const FRAMEWORK:&str="semio.framework";
const CLIPBOARD_GRANT:&str="clipboard-raster.grant";
/// 🚫️ Refuses reserved clipboard requests and already-attributed document effects from raw producers.
pub fn accepts_raw(effect:&Effect)->bool{
    match effect{
        Effect::LoadOperationDocument{..}=>false,
        Effect::InvokeExtension{extension_id,capability,..} if extension_id==FRAMEWORK && capability==CLIPBOARD_GRANT=>false,
        _=>true,
    }
}
