#!/usr/bin/env python3
"""📤️ `artifact_export` answers a file up to 128 KiB whole and a larger one with its size, SHA-256, media type and first
page; the other pages are read from `semio://result/…`, each inside the untrusted envelope, all of the bytes of that one
export, only by the session that made it. Gateway only. python3 apply.py --root <tree> [--check] (safe to run twice)."""
import pathlib, subprocess, sys
if "--check" not in sys.argv and any("live-tree/view" in argument for argument in sys.argv) and subprocess.run([sys.executable, str(pathlib.Path(__file__).resolve().parents[1] / "view-may-write.py")]).returncode:
    sys.exit(1)
import argparse
import pathlib
import sys

MCP = "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/"
PAGED = MCP + "🖥️ui/📄️paged-result/🦀️.rs"
ARTIFACT = MCP + "🗿️artifact/🦀️.rs"

ENCODER = """/// 📏️ The most a file's bytes may weigh to be answered whole.
pub const FILE_INLINE_BYTES: usize = 1 << 17;

/// 🔢️ Standard base64 with padding.
pub fn base64_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let triple = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let packed = (u32::from(triple[0]) << 16) | (u32::from(triple[1]) << 8) | u32::from(triple[2]);
        out.push(ALPHABET[(packed >> 18) as usize & 63] as char);
        out.push(ALPHABET[(packed >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { ALPHABET[(packed >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { ALPHABET[packed as usize & 63] as char } else { '=' });
    }
    out
}

/// 🗂️ Paged results, each readable only by the session that was handed its summary."""

TEXT = [
    (PAGED, "pub fn answer_file", [
        ("/// 🗂️ Paged results, each readable only by the session that was handed its summary.", ENCODER),
        ("#[cfg(test)]\n#[path = \"🧪️tests/🦀️.rs\"]\nmod tests;\n", "#[cfg(test)]\n#[path = \"🧪️tests/🦀️.rs\"]\nmod tests;\n\n#[cfg(test)]\n#[path = \"🧪️tests/📤️export/🦀️.rs\"]\nmod file_answer_laws;\n"),
        ("    text: Arc<str>,\n}\n", "    text: Arc<str>,\n    envelope: Option<serde_json::Value>,\n}\n"),
        ("        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);\n        entries.retain(|entry| entry.owner != owner || entry.sha256 != sha256);\n        entries.push_back(PagedResult { owner: owner.to_string(), sha256, text: text.into() });\n        let mut held: usize = entries.iter().map(|entry| entry.text.len()).sum();\n        while held > self.store_bytes && entries.len() > 1 {\n            held -= entries.pop_front().map_or(0, |entry| entry.text.len());\n        }\n        summary\n    }\n",
         """        self.keep(PagedResult { owner: owner.to_string(), sha256, text: text.into(), envelope: None });
        summary
    }

    /// 📤️ The SHA-256 of one file and its `envelope` around it: the whole file as base64 up to [`FILE_INLINE_BYTES`], else
    /// its first page and how to read the others, each a run of whole base64 groups inside the same envelope. Every page is
    /// of these bytes, whatever their document becomes later, and only `owner` reads it.
    pub fn answer_file(&self, owner: &str, data: &[u8], mut envelope: serde_json::Value) -> (String, serde_json::Value) {
        let mut hash = framework_hash::Sha256::new();
        hash.update(data);
        let sha256 = framework_hash::hex_lower(&hash.finalize());
        let encoded = base64_encode(data);
        if data.len() <= FILE_INLINE_BYTES {
            envelope["content"] = serde_json::json!({ "contentBase64": encoded });
            return (sha256, envelope);
        }
        let page_bytes = self.file_page_bytes();
        let key = format!("file-{sha256}");
        let pages = serde_json::json!({ "resource": format!("{RESULT_RESOURCE_PREFIX}{key}/{{page}}"), "sha256": sha256, "totalBytes": data.len(), "pageBytes": page_bytes / 4 * 3, "pageCount": encoded.len().div_ceil(page_bytes), "encoding": "base64" });
        let first = encoded[..page_bytes.min(encoded.len())].to_string();
        self.keep(PagedResult { owner: owner.to_string(), sha256: key, text: encoded.into(), envelope: Some(envelope.clone()) });
        envelope["content"] = serde_json::json!({ "contentBase64": first, "pages": pages });
        (sha256, envelope)
    }

    /// 📏️ The base64 characters of one file page: whole groups, at most a page and at most what [`FILE_INLINE_BYTES`] encode to,
    /// so a file above the limit always has a second page.
    fn file_page_bytes(&self) -> usize {
        (self.page_bytes & !3).min(FILE_INLINE_BYTES / 3 * 4)
    }

    fn keep(&self, result: PagedResult) {
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        entries.retain(|entry| entry.owner != result.owner || entry.sha256 != result.sha256);
        entries.push_back(result);
        let mut held: usize = entries.iter().map(|entry| entry.text.len()).sum();
        while held > self.store_bytes && entries.len() > 1 {
            held -= entries.pop_front().map_or(0, |entry| entry.text.len());
        }
    }
"""),
        ("""        let text = self.entries.lock().unwrap_or_else(PoisonError::into_inner).iter().find(|entry| entry.owner == owner && entry.sha256 == sha256).map(|entry| Arc::clone(&entry.text)).ok_or_else(gone)?;
        if page >= text.len().div_ceil(self.page_bytes) {
            return Err(gone());
        }
""", """        let (text, envelope) = self.entries.lock().unwrap_or_else(PoisonError::into_inner).iter().find(|entry| entry.owner == owner && entry.sha256 == sha256).map(|entry| (Arc::clone(&entry.text), entry.envelope.clone())).ok_or_else(gone)?;
        let page_bytes = if envelope.is_some() { self.file_page_bytes() } else { self.page_bytes };
        if page >= text.len().div_ceil(page_bytes) {
            return Err(gone());
        }
"""),
        ("        Ok(text[boundary(page * self.page_bytes)..boundary((page + 1).saturating_mul(self.page_bytes))].to_string())\n",
         """        let part = &text[boundary(page * page_bytes)..boundary((page + 1).saturating_mul(page_bytes))];
        Ok(match envelope {
            Some(mut envelope) => {
                envelope["content"] = serde_json::json!({ "contentBase64": part, "page": page, "pageCount": text.len().div_ceil(page_bytes) });
                envelope.to_string()
            }
            None => part.to_string(),
        })
"""),
    ]),
    (ARTIFACT, "answer_file(", [
        ("""        let text = format!("exported {artifact_id} through `{answered_port}` ({} byte(s))", data.len());
        let structured = serde_json::json!({""",
         """        let (sha256, untrusted) = semio_os_mcp_wire::paged_result::paged_results().answer_file(&owner.session.0, &data, untrusted_content(&provenance, serde_json::Value::Null));
        let mut text = format!("exported {artifact_id} through `{answered_port}` ({} byte(s))", data.len());
        if let Some(resource) = untrusted.pointer("/content/pages/resource").and_then(serde_json::Value::as_str) {
            text.push_str(&format!(" — the answer holds the first page; read the others from {resource} — die Antwort enthält die erste Seite; die weiteren unter {resource} lesen"));
        }
        let structured = serde_json::json!({"""),
        ("""            "mimeType": serde_json::Value::Null,
            "pluginId": plugin_id,""", """            "mimeType": serde_json::Value::Null,
            "mediaType": media_type(&descriptor),
            "sha256": sha256,
            "pluginId": plugin_id,"""),
        ("""            "untrusted": untrusted_content(&provenance, serde_json::json!({ "contentBase64": base64_encode(&data) })),
        });""", """            "untrusted": untrusted,
        });"""),
        ("""/// 🔢️ Standard base64 of the exported bytes — the `contentBase64` field `artifact.export`'s own
/// output schema declares.
pub(crate) fn base64_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let triple = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let packed = (u32::from(triple[0]) << 16) | (u32::from(triple[1]) << 8) | u32::from(triple[2]);
        out.push(ALPHABET[(packed >> 18) as usize & 63] as char);
        out.push(ALPHABET[(packed >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { ALPHABET[(packed >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { ALPHABET[packed as usize & 63] as char } else { '=' });
    }
    out
}

""", """pub(crate) use semio_os_mcp_wire::paged_result::base64_encode;

/// 🎞️ `class/form` of the media the exporting app declared in its descriptor, when it declared one.
fn media_type(descriptor: &[u8]) -> Option<String> {
    use semio_framework_value::DslValue;
    let member = |value: DslValue, name: &str| match value {
        DslValue::Object(entries) => entries.into_iter().find(|(key, _)| key.as_str() == name).map(|(_, value)| value),
        _ => None,
    };
    let media = member(semio_os_kernel::os_pack::pack_rt::decode_wire_value(descriptor).ok()?, "mediaType")?;
    let class = member(media.clone(), "class")?;
    let form = member(media, "form")?;
    Some(format!("{}/{}", class.as_str()?, form.as_str()?))
}

"""),
    ]),
    (MCP + "🧬️schema/📄️artifact-tool-schemas/🦀️.rs", '"mediaType"', [
        ("""            "mimeType": { "type": ["string", "null"] },
            "pluginId": { "type": "string" },
            "contentBytes": { "type": "integer" },""", """            "mimeType": { "type": ["string", "null"] },
            "mediaType": { "type": ["string", "null"] },
            "sha256": { "type": "string" },
            "pluginId": { "type": "string" },
            "contentBytes": { "type": "integer" },"""),
        ('''untrusted_content_shape_with(serde_json::json!({ "type": "object", "properties": { "contentBase64": { "type": "string" } }, "required": ["contentBase64"], "additionalProperties": false })),''',
         '''untrusted_content_shape_with(serde_json::json!({ "type": "object", "properties": { "contentBase64": { "type": "string" }, "pages": { "type": "object", "properties": { "resource": { "type": "string" }, "sha256": { "type": "string" }, "totalBytes": { "type": "integer" }, "pageBytes": { "type": "integer" }, "pageCount": { "type": "integer" }, "encoding": { "const": "base64" } }, "required": ["resource", "sha256", "totalBytes", "pageBytes", "pageCount", "encoding"], "additionalProperties": false } }, "required": ["contentBase64"], "additionalProperties": false })),'''),
        ('"required": ["artifactId", "format", "contentBytes", "untrusted"],', '"required": ["artifactId", "format", "contentBytes", "sha256", "untrusted"],'),
    ]),
]


def schema_json(source):
    start = source.index('"ArtifactExportOutput": {')
    end = source.index('\n    "', start + 10)
    block = source[start:end]
    if '"mediaType"' in block:
        return source
    pages = ['"pages": {', '  "additionalProperties": false,', '  "properties": {']
    for name, shape in (("encoding", '"const": "base64"'), ("pageBytes", '"type": "integer"'), ("pageCount", '"type": "integer"'), ("resource", '"type": "string"'), ("sha256", '"type": "string"'), ("totalBytes", '"type": "integer"')):
        pages += [f'    "{name}": {{', f"      {shape}", "    },"]
    pages[-1] = "    }"
    pages += ["  },", '  "required": [', '    "resource",', '    "sha256",', '    "totalBytes",', '    "pageBytes",', '    "pageCount",', '    "encoding"', "  ],", '  "type": "object"', "}"]
    content = '                "contentBase64": {\n                  "type": "string"\n                }\n'
    edits = [
        ('        "mimeType": {', '        "mediaType": {\n          "type": [\n            "string",\n            "null"\n          ]\n        },\n        "mimeType": {'),
        ('        "untrusted": {', '        "sha256": {\n          "type": "string"\n        },\n        "untrusted": {'),
        (content, content[:-1] + ",\n" + "".join(f"                {row}\n" for row in pages)),
        ('        "contentBytes",\n', '        "contentBytes",\n        "sha256",\n'),
    ]
    for anchor, text in edits:
        if block.count(anchor) != 1:
            sys.exit(f"anchor found {block.count(anchor)} times in ArtifactExportOutput: {anchor!r}")
        block = block.replace(anchor, text)
    return source[:start] + block + source[end:]


def schema_ts(source):
    start = source.index("export type ArtifactExportOutput = {")
    end = source.index("\n};", start)
    block = source[start:end]
    if '"mediaType"' in block:
        return source
    edits = [
        ('  readonly "mimeType"?: string | null;\n', '  readonly "mediaType"?: string | null;\n  readonly "mimeType"?: string | null;\n'),
        ('  readonly "untrusted": {\n', '  readonly "sha256": string;\n  readonly "untrusted": {\n'),
        ('      readonly "contentBase64": string;\n', '      readonly "contentBase64": string;\n      readonly "pages"?: {\n        readonly "encoding": "base64";\n        readonly "pageBytes": number;\n        readonly "pageCount": number;\n        readonly "resource": string;\n        readonly "sha256": string;\n        readonly "totalBytes": number;\n      };\n'),
    ]
    for anchor, text in edits:
        if block.count(anchor) != 1:
            sys.exit(f"anchor found {block.count(anchor)} times in the TypeScript ArtifactExportOutput: {anchor!r}")
        block = block.replace(anchor, text)
    return source[:start] + block + source[end:]


FILES = [(MCP + "🖥️ui/📄️paged-result/🧪️tests/📤️export/🦀️.rs", "laws.rs"), (MCP + "🖥️ui/📄️paged-result/🧪️tests/📤️export/🧫️fixtures/📤️export.json", "cases.json")]


def main():
    arguments = argparse.ArgumentParser()
    arguments.add_argument("--root", required=True, type=pathlib.Path)
    arguments.add_argument("--check", action="store_true")
    options = arguments.parse_args()
    planned = []
    for relative, marker, edits in TEXT:
        path = options.root / relative
        source = path.read_text(encoding="utf-8")
        if marker in source:
            continue
        for anchor, text in edits:
            if source.count(anchor) != 1:
                sys.exit(f"anchor found {source.count(anchor)} times in {relative}: {anchor[:90]!r}")
            source = source.replace(anchor, text)
        planned.append((path, source, relative))
    for relative, change in ((MCP + "🧬️schema/🔣️.json", schema_json), (MCP + "🧬️schema/🟦️.ts", schema_ts)):
        path = options.root / relative
        source = path.read_text(encoding="utf-8")
        if change(source) != source:
            planned.append((path, change(source), relative))
    for target, name in FILES:
        content = (pathlib.Path(__file__).parent / name).read_text(encoding="utf-8")
        path = options.root / target
        if not path.is_file() or path.read_text(encoding="utf-8") != content:
            planned.append((path, content, target))
    for path, text, relative in planned:
        if not options.check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        print(f"{'would change' if options.check else 'changed'}: {relative}")
    if not planned:
        print("applied already")


if __name__ == "__main__":
    main()
