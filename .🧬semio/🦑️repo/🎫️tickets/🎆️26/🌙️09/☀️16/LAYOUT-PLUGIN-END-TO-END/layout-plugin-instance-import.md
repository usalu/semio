# Layout Plugin Instance Import

The managed Layout component run reported E0425 at the `validate_ui_dispatch_classification` call in `semio-plugin-instance-app`. The current live source already imports the function from `semio_plugin_window_kits`, whose public implementation has the matching signature; the instance manifest already declares that dependency. The source therefore contains the narrowly required repair after the failing run. No production edit or duplicate compilation was performed.

The same output records a kernel unit exit but supplies no separate compiler diagnostic for it. It remains unverified rather than treated as the same error. Retry against the current source for actual compiler evidence.
