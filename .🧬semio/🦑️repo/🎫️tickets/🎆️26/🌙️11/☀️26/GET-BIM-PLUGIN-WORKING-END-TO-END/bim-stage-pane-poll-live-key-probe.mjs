(async function main() {
  const fs = require("fs"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", input = gen + "bim-pane-poll-rejection-probe/", out = gen + "bim-pane-poll-live-key-probe/", sha = (x) => Bun.SHA256.hash(x, "hex"), review = fs.readFileSync(input + "review.json");
  assert.equal(sha(review), "78d48f8fa63f5d812d92117d15d07315e6fe9c120b187c90164c0e8c8e94f596");
  const data = JSON.parse(review);
  fs.mkdirSync(out, { recursive: !0 });
  for (const row of data.changes) {
    let bytes = fs.readFileSync(input + row.after);
    assert.equal(sha(bytes), row.after);
    if (row.path.includes("\uD83E\uDEA2\uFE0Fbridge/\uD83E\uDD80\uFE0F.rs")) {
      let s = bytes.toString();
      const a = "fn pane_poll_enabled(_: &wit_pane_poll::PanePollInput) -> bool { false }", b = `fn pane_poll_enabled(_: &wit_pane_poll::PanePollInput) -> bool { false }

/// \uD83D\uDD11\uFE0F Compares the typed poll fact with the runtime's live instance lifetime.
fn pane_poll_matches_live<PA: semio_plugin_reactor_app::PluginApp>(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>, input: &wit_pane_poll::PanePollInput) -> bool {
    if input.transition_sequence == 0 || input.pane_epoch == 0 || input.window_id.is_empty() || input.window_id.len() > 256 || input.window_kind_id.is_empty() || input.window_kind_id.len() > 256 { return false; }
    runtime.live_instance_key(input.lifetime.instance_id).is_ok_and(|key| {
        let live = key.lifetime();
        live.instance_id == input.lifetime.instance_id && live.activation_generation == input.lifetime.activation_generation && live.guest_lifetime == input.lifetime.guest_lifetime
    })
}`;
      assert.equal(s.split(a).length, 2);
      s = s.replace(a, b);
      const guard = 'if !pane_poll_enabled(input) { return Err(staging_fault("pane lifecycle poll ingress disabled").into()); }';
      assert.equal(s.split(guard).length, 2);
      s = s.replace(guard, 'if !pane_poll_enabled(input) || !pane_poll_matches_live(runtime, input) { return Err(staging_fault("pane lifecycle poll ingress disabled or foreign").into()); }');
      bytes = Buffer.from(s);
      row.after = sha(bytes);
    }
    fs.writeFileSync(out + row.after, bytes);
  }
  const result = JSON.stringify(data, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), changes: data.changes.length }));
})();
