//! 📇️ The `norm-product-data` plugin component: the one cdylib of `semio-hub-norm-product-data`, holding only its entry point.

#![recursion_limit = "256"]

semio_plugin::plugin_exports!(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, semio_hub_norm_product_data::plugin, semio_hub_norm_product_data::NormProductDataApps);
