(async function main() {
  const fs = require("fs"), assert = require("assert/strict"), gen = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/", base = gen + "bim-pane-ack-baseline-owner-stage/", tokens = gen + "bim-pane-refresh-grant-token-stage/", sha = (x) => Bun.SHA256.hash(x, "hex"), b = fs.readFileSync(base + "review.json"), t = fs.readFileSync(tokens + "review.json");
  assert.equal(sha(b), "3dcdeb73e7a367654d8d92f9b6f0c9f9220fd150dfe367347fe49ec4703c9d8b");
  assert.equal(sha(t), "d73274f0a3d920e35b18d41f94e94dbbbfdd4099dbf9ea366decc90e2811ac3f");
  const row = JSON.parse(b).changes.find((x) => x.path.includes("ready-patches-and-publication-acks"));
  let source = fs.readFileSync(base + row.after, "utf8");
  assert.equal(sha(source), row.after);
  const anchor = "    /// \uD83D\uDD0E\uFE0F Compares a retained ACK baseline with a completed later reconcile root.", add = `    /// \uD83E\uDDF7\uFE0F Compares only the exact request bound to an original reconcile grant.
    /// A match remains a candidate; the caller must verify authenticated pane custody before output.
    pub fn matches_pane_refresh_baseline(&self, live: NativeCloseKey, surface: &ui_contract::SurfaceId, request: &semio_framework::kernel::PaneRefreshRequest, token: &PaneRefreshGrantToken, baseline: &PaneAcknowledgedBaseline) -> Result<bool, &'static str> {
        if token.key != live || !token.matches_request(request) { return Ok(false); }
        let state = self.state.try_borrow().map_err(|_| "pane refresh target is busy")?;
        let Some(slot) = state.slots.get(token.surface_index).and_then(Option::as_ref) else { return Ok(false) };
        if slot.key != live || slot.surface != *surface || slot.generation != token.generation { return Ok(false); }
        drop(state);
        self.matches_issued_ack_baseline(live, surface.as_ref(), token.generation, baseline)
    }

`;
  assert.equal(source.split(anchor).length, 2);
  source = source.replace(anchor, add + anchor);
  const out = gen + "bim-pane-refresh-baseline-join-stage/";
  fs.mkdirSync(out, { recursive: !0 });
  const after = sha(source);
  fs.writeFileSync(out + after, source);
  const result = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes: [{ path: row.path, before: row.after, after, source: "object", stage: "host" }], nativePin: "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01" }, null, 2) + `
`;
  fs.writeFileSync(out + "review.json", result);
  console.log(JSON.stringify({ reviewSha256: sha(result), after }));
})();
