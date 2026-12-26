"""📇️ A folder load without a usable head asks the head courier for one, so that the slow opening happens once per document,
read-only use included. Writes into the live tree; rerunnable. `--check` only verifies the anchor."""
import pathlib, sys

path = pathlib.Path("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🔀️routing-and-shell-routed/🦀️.rs")
anchor = "        channel.ensure_document_backbone(instance, scope)?;\n        if self.folder.is_some() { self.seeded.lock()"
added = """        #[cfg(not(target_arch = "wasm32"))]
        if loading {
            if let Some(folder) = self.folder.as_deref().filter(|folder| [folder.to_path_buf(), folder.join(".semio")].iter().all(|path| std::fs::metadata(path).is_ok_and(|metadata| !metadata.permissions().readonly()))) {
                head_courier::HeadCourier::saved(&self.heads, &self.channels, folder, route, instance, artifact_id, &document.pack, &document.spr, channel.head_call_limit_milliseconds());
            }
        }
"""
text = path.read_text()
if added in text:
    print("applied already")
    raise SystemExit
assert text.count(anchor) == 1, ("anchor", text.count(anchor))
if "--check" in sys.argv:
    print("anchor holds")
    raise SystemExit
path.write_text(text.replace(anchor, anchor.replace("        if self.folder.is_some() { self.seeded.lock()", added + "        if self.folder.is_some() { self.seeded.lock()")))
print("applied")
