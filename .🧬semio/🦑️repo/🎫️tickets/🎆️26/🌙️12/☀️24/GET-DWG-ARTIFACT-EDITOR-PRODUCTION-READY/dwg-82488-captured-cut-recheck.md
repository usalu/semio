# 82488 captured cut recheck

The official run log `.cache/f/runs/20261228T090911402Z-45097-xysvmc/output.log` reports capture `d6441c29774c`, 204574 files, 1918 MiB after two observations. It reports live hub Cargo.lock current and refreshed the root Cargo.lock inside the temporary snapshot; the latter statement is not a hub-lock refresh.

The captured `🌎️hub/Cargo.lock` has SHA-256 `dc121befcc0be8e171303d8f65077419b978a63984a4785cac4d625150df25c3`. A text comparison with the authenticated prior hydrated donor `dec9f2a3cb07faa7d4af235e25c0883e9d0e2678dbc1b42d5bfbdf3f66ee7be6` selected package names containing `stdio-dwg` or `stdio-cad`: all 87 donor names are present and 86 blocks match; the captured editor block additionally names the panels package, and the captured lock includes that additional panel package. This is a bounded name-based comparison, not a complete 43-manifest or 811-record closure proof.

Captured site-grant, AC1018 block table importer, and DWG panel Rust source were byte-identical to their live files when read. This sample is not a complete source-continuity proof and the outer cut is not the later prepared browser cut. No source was altered and no job was launched.
