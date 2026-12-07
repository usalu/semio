/** 🔣 Compares the native Clipboard UTF-8 receiver with independent decoders. */
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { spawnSync } from "node:child_process";

const ticket = import.meta.dir;
const root = process.cwd();
const generated = join(ticket, "🗑️generated");
const source = readFileSync(join(root, "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🏃️host/📋️text-copy/🦀️.rs"), "utf8");
const fixture = JSON.parse(readFileSync(join(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/📋️clipboard-content/🔣️text-stream.json"), "utf8")) as { text: string | null; chunks: number[][] }[];
const rows = [];
for (const { text, chunks } of fixture) {
    let actual: string | null;
    try {
        const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
        actual = chunks.map(chunk => decoder.decode(Uint8Array.from(chunk), { stream: true })).join("") + decoder.decode();
    } catch {
        actual = null;
    }
    assert.equal(actual, text);
    const pages = "&[" + chunks.map(chunk => "&[" + chunk.map(byte => byte + "u8").join(",") + "] as &[u8]").join(",") + "] as &[&[u8]]";
    const result = text === null ? "None" : "Some(&[" + Array.from(new TextEncoder().encode(text), byte => byte + "u8").join(",") + "] as &[u8])";
    rows.push("(" + pages + "," + result + ")");
}
const harness = `
#[test]
fn shared_multichunk_fixtures() {
    for (chunks, expected) in [${rows.join(",")}] {
        let mut decoder = ClipboardUtf8Page::default();
        let mut result = String::new();
        let decoded = chunks.iter().try_for_each(|chunk| decoder.append(chunk, &mut result)).and_then(|_| decoder.finish());
        assert_eq!(decoded.ok().map(|_| result.as_bytes()), expected);
    }
}
#[test]
fn all_split_positions_match_standard_utf8() {
    let mut seed = 0x0744_2026u32;
    for len in 0..=8 {
        for _ in 0..1024 {
            let mut bytes = [0u8; 8];
            for byte in &mut bytes[..len] {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                *byte = (seed >> 24) as u8;
            }
            for cut in 0..=len {
                let mut decoder = ClipboardUtf8Page::default();
                let mut text = String::new();
                let value = decoder.append(&bytes[..cut], &mut text)
                    .and_then(|_| decoder.append(&bytes[cut..len], &mut text))
                    .and_then(|_| decoder.finish()).ok().map(|_| text);
                assert_eq!(value.as_deref(), std::str::from_utf8(&bytes[..len]).ok());
            }
        }
    }
}
`;
const input = join(generated, "native-clipboard-text-stream.rs");
const binary = join(generated, "native-clipboard-text-stream" + (process.platform === "win32" ? ".exe" : ""));
writeFileSync(input, source + harness);
const toolchain = Bun.TOML.parse(readFileSync(join(root, "rust-toolchain.toml"), "utf8")) as { toolchain: { channel: string } };
const built = spawnSync("rustup", ["run", toolchain.toolchain.channel, "rustc", "--edition", "2024", "--test", "--crate-name", "clipboard_text_stream", input, "-o", binary], { stdio: "inherit" });
assert.equal(built.status, 0);
assert.equal(spawnSync(binary, [], { stdio: "inherit" }).status, 0);
console.log("TextDecoder matched", rows.length, "shared fixtures");
