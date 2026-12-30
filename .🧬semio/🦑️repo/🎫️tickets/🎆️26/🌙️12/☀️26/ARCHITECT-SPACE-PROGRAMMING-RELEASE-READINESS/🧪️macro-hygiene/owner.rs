pub struct TypedEffectHandoff(pub u8);
pub trait PluginApp { fn handoff(&self) -> crate::TypedEffectHandoff; }
pub struct Inner;
impl PluginApp for Inner { fn handoff(&self) -> crate::TypedEffectHandoff { TypedEffectHandoff(7) } }
#[macro_export]
macro_rules! hygienic_dispatch {
 ($name:ident) => { impl $crate::PluginApp for $name { fn handoff(&self) -> $crate::TypedEffectHandoff { match self { Self::Inner(inner) => $crate::PluginApp::handoff(inner) } } } };
}
#[macro_export]
macro_rules! legacy_dispatch {
 ($name:ident) => { impl $crate::PluginApp for $name { fn handoff(&self) -> ::semio_plugin_reactor_app::TypedEffectHandoff { match self { Self::Inner(inner) => $crate::PluginApp::handoff(inner) } } } };
}
