# Fixed directory state audit

The current leases partition contains fixed.dmg and image.json, while fixedPersistentState reads the receipt and then lstats the newly selected fixed.dir. The directory is absent, causing ENOENT. Its existing mount is active: parent device 16777225 and m device 16777239; m contains data and s. The receipt binds the previous backing and lacks the new platform field. No existing files or mounts were changed.

The published reset profile is limited to graph, nx, rust, products and dependencies; reset itself opens leases first. It cannot reset or rebirth this active leases partition. An automatic deletion or detachment would violate active custody.

The supported SEMIO_MACHINE_STATE_DIRECTORY absolute environment setting relocates checkout machine state, including leases, graph and products, to a distinct root. The host-capacity gate normally remains at the machine-wide host-capacity directory unless its separate override is set. This is a separate cache generation; retained WFC/browser receipts under the old products root are not automatically available there, and provisioning and build remain untested. No commands were launched with a new root.
