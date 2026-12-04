import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";

const directory = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/";
const root = new URL(process.argv.includes("--baseline") ? "../../../../../../../.cache/s/6168c7d7756b/" : "../../../../../../../", import.meta.url);
const source = await readFile(new URL(directory + "🧊️renderer/🧾️frame-build/🦀️.rs", root), "utf8");
const packetBody = source.slice(source.indexOf("impl FrameEnginePackets {"), source.indexOf("pub struct AppFrameBuild {"));
const afterChrome = source.slice(source.indexOf("impl AppFrameAfterChrome {"));
const take = (needle: string) => {
  const start = packetBody.indexOf(needle);
  if (start < 0) return "";
  const body = packetBody.indexOf("{", start);
  let depth = 1, end = body + 1;
  for (; end < packetBody.length && depth; end++) {
    if (packetBody[end] === "{") depth++;
    if (packetBody[end] === "}") depth--;
  }
  assert.equal(depth, 0);
  return packetBody.slice(start, end).replaceAll(
    "semio_renderer_wgpu_engine_registry::prepared_engine_canvas::EngineCanvasPacket", "TestEnginePacket",
  );
};
const methods = ["pub fn pop(", "fn last_mut(", "pub fn is_empty(", "pub fn terminal_is_empty(",
  "pub fn backing_retirement_demands(", "pub fn close_backing_step(", "pub fn close_step("].map(take).join("\n");
const branch = afterChrome.match(/        if let Some\(packets\) = self\.engine_packets\.as_mut\(\) \{[\s\S]*?\n        \}/u)?.[0] ?? "";
const fixture = await readFile(new URL("../../../../../../../" + directory + "🏃️app-runtime/🧪️tests/🔣️.csv", import.meta.url), "utf8");
const template = await readFile(new URL("fem-wgpu-retirement-native-reference.rs", import.meta.url), "utf8");
const test = `
#[test]
fn settles_the_production_engine_packet_branch() {
    let grant = RetainedCloneGrant { maximum_items: 256, maximum_copy_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    for row in ${JSON.stringify(fixture)}.lines().skip(1) {
        let expected: Vec<usize> = row.split(',').map(|value| value.parse().unwrap()).collect();
        let mut packets = FrameEnginePackets { slots: [const { None }; FRAME_ENGINE_PACKET_PAGES], len: expected[1] };
        for slot in packets.slots.iter_mut().take(expected[0]) { *slot = Some(Box::new([const { None }; FRAME_ENGINE_PACKET_PAGE_SLOTS])); }
        if expected[1] > 0 { packets.slots[0].as_mut().unwrap()[0] = Some(TestEnginePacket(true)); }
        let mut frame = AppFrameAfterChrome { engine_packets: Some(packets) };
        let mut totals = RetainedCloneProgress::default();
        let mut cx = StepContext { grant: RetainedCloneGrant { maximum_items: 0, ..grant }, totals: &mut totals };
        frame.close_step(&mut cx).unwrap();
        assert_eq!(cx.totals.copied_items, 0);
        assert!(frame.engine_packets.is_some());
        cx.grant = grant;
        for _ in 0..expected[3] { frame.close_step(&mut cx).unwrap(); }
        assert!(frame.engine_packets.is_none());
        assert_eq!(cx.totals.copied_items, expected[3]);
        assert_eq!(cx.totals.released_bytes, expected[2] * size_of::<FrameEnginePacketPage>());
    }
}
`;
const generated = template.replace("@@PACKET_METHODS@@", methods).replace("@@AFTER_CHROME_PACKET_CLOSE@@", branch) + test;
const name = process.argv.includes("--baseline") ? "old" : "new";
await writeFile(new URL(`🗑️generated/fem-retirement-${name}.rs`, import.meta.url), generated);
