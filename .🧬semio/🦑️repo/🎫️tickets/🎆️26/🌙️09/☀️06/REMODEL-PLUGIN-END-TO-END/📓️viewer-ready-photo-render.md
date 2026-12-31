# Viewer photo render and acceptance

The Viewer resource-backed Model now draws only available bounded photo payloads during render. It uses a validated saved thumbnail, the finished original-photo worker result, an original that already fits the thumbnail envelope, or a cached gallery preview. It no longer synchronously assembles and resizes the full selected original. The Editor-only fallback is retained for a selected camera without a saved binding or warmed gallery, pending a shared worker.

The public IO law uses a 300×150 source with no stored thumbnail and sees an empty cold plane set. When the renderer receives the prepared PNG for that exact original content key, it sees both expected camera instances with one shared mesh resource and a single selected instance. The existing Editor fallback law remains. PNGjs verified the fixture dimensions and CRCs. The named `public-io` Cargo test now mounts the public IO and photo projection laws.

The browser oracle independently maps the single-stream figure sample's camera IDs to the ordered manifest, then compares live photo textures to the camera's expected source and every other source with Sharp. Local oracle checks and syntax passed. The browser test requires the fresh native candidate.

Editor and Viewer now hide a selected occurrence label while their assembly is hidden and retain the selection when the user returns to the component representation. The browser journey checks both sides of that switch. It passed syntax checking and awaits the same candidate.

Source parsing passed and the repository compile-unit limits reported zero over. Native tests and release acceptance remain pending.
