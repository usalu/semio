//! 🔤️ The `stdio-text` plugin component: the one cdylib of `semio-hub-stdio-text`, holding only its entry point.

semio_plugin::plugin_exports!(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, semio_hub_stdio_text::plugin, semio_hub_stdio_text::StdioTextApps);
