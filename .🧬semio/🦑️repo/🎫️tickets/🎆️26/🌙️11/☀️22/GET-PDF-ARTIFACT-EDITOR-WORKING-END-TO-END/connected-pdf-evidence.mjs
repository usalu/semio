import { isDeepStrictEqual } from "node:util";

export const CONNECTED_TEXT = "Shared PDF caret probe";
export const CONNECTED_AGENT_TEXT = "Shared PDF agent insert";
export const CONNECTED_FILE = "live-chrome-export.pdf";

const digest = /^[0-9a-f]{64}$/u;

/** 🧾️ Admits only connected verdicts bound to the same staged PDF product and observed browser output. */
export function connectedPdfVerdicts(report, product, exportVerified) {
  if (report?.schema !== "semio.pdf.connected-acceptance/v1" || !isDeepStrictEqual(report.product, product)
    || !Object.values(product).length || !Object.values(product).every(hash => digest.test(hash))) {
    throw new Error("The connected evidence does not match the verified staged PDF product");
  }
  const peers = report.joined;
  const rosters = Array.isArray(peers) && peers.length === 2 && peers.every(peer => Array.isArray(peer.peers)
    && peer.peers.length === 2 && peer.peers[0] !== peer.peers[1]);
  const samePair = rosters && [...peers[0].peers].sort().join() === [...peers[1].peers].sort().join();
  const files = report.served;
  const served = Array.isArray(files) && files.length === 2 && files.every(browser =>
    Array.isArray(browser) && browser.some(file => file.name.endsWith(".wasm") && product[file.name] === file.sha256));
  const shared = samePair && served && report.closed === true && report.peerCleanup === true
    && report.productStable === true && digest.test(report.catalogGeneration)
    && report.artifact?.kind === "s.stdio.pdf" && Boolean(report.artifact?.space && report.artifact?.document)
    && Array.isArray(report.paths) && report.paths.length === 2 && report.paths[0] === report.paths[1]
    && report.remoteText === CONNECTED_TEXT;
  const observed = marker => shared && marker?.appeared === true && marker.marker?.actor
    && peers[0].peers.includes(`peer:${marker.marker.actor}`)
    && `peer:${marker.marker.actor}` !== report.localActor && peers[0].peers.includes(report.localActor)
    && [marker.marker.x, marker.marker.y, marker.marker.width, marker.marker.height].every(Number.isFinite)
    && marker.marker.width > 0 && marker.marker.height > 0;
  const chrome = report.export;
  const exported = shared && exportVerified && chrome?.pass === true && chrome.audience === "chrome"
    && chrome.action === "saveArtifactFile" && chrome.declaration === "exportMediaFile"
    && chrome.hidden === true && chrome.outputPort === "artifact:native" && digest.test(chrome.sha256)
    && chrome.markers?.length === 2 && chrome.markers.includes(CONNECTED_TEXT) && chrome.markers.includes(CONNECTED_AGENT_TEXT);
  return [
    ["authenticated PDF peer sees the pointer on its page", observed(report.pointer)],
    ["authenticated PDF peer pointer disappears after the pointer leaves", observed(report.pointer) && report.pointer.cleared === true],
    ["authenticated PDF peer sees the caret on its text surface", observed(report.caret)],
    ["authenticated PDF peer caret disappears after the text surface blurs", observed(report.caret) && report.caret.cleared === true],
    ["chrome Save runs the hidden native export and both readers verify the edited PDF", exported],
  ].map(([step, pass]) => ({ suite: "connected", step, pass: pass === true }));
}
