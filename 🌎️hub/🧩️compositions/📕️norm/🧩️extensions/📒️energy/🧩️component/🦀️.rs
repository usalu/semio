//! 📒️ The `norm-energy` plugin component: the one cdylib of `semio-hub-norm-energy`, holding only its entry point.

#![recursion_limit = "256"]

semio_plugin::plugin_exports!(semio_hub_norm_energy::MOUNTED_POLICY, semio_hub_norm_energy::plugin, semio_hub_norm_energy::NormEnergyApps);
