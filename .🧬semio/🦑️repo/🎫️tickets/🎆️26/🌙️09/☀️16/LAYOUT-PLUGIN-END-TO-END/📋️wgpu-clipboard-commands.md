# WGPU Clipboard Command Routing

Copy, Cut and Paste now enter the native renderer's app command port. The selected session must own the command; clipboard commands retain the exact focused or explicitly addressed window, reject absent or foreign windows, and bind the latest typed workspace fragment to Paste without overriding a supplied fragment or placement. The existing effect funnel continues to store each ClipboardWrite. Editable input controls retain priority because the shell shortcut path runs only when no input owns focus.

The native shortcut test installs an explicit command test adapter, so it checks the actual command wire and returned ClipboardWrite rather than an action callback. The former window Actions-form fixture now checks the app command and absence from window actions.

External system clipboard: native retained text editors have a text clipboard bridge, but artifact ClipboardWrite only stores a workspace ClipboardFragment. The current editor clipboard producer consumes a typed fragment, not arbitrary system text, so external artifact copy/paste needs a defined representation and import path.

The host now projects the admitted window through the existing ViewModel instance selector before sending its command. This keeps the window ID and kind together and reads utility state from that exact instance. The native shortcut fixture deliberately seeds an old pane kind and utility before sending Copy and Paste, then checks the guest's incoming context. The independent SQLite fixture check reproduced the missing projection before the change and passed afterward. The changed Rust files parsed with the pinned formatter.

The remote test-file lookup could not identify the custom included test's Cargo target. The owner was found in the WGPU input companion crate, `semio-renderer-wgpu-shell-tests-input-2`. A managed `cargo test --lib workspace_clipboard` for that crate started under the broker at 05:59 UTC and is pending.
