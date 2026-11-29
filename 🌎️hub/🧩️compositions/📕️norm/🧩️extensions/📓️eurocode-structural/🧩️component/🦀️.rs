//! 📓️ The `norm-eurocode-structural` plugin component: the one cdylib of `semio-hub-norm-eurocode-structural`, holding only its entry point.

#![recursion_limit = "256"]

semio_plugin::plugin_exports!(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, semio_hub_norm_eurocode_structural::plugin, semio_hub_norm_eurocode_structural::NormEurocodeStructuralApps);
