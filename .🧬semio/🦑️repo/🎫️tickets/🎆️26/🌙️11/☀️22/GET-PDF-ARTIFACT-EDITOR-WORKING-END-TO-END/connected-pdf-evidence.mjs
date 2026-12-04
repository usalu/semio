import { editorCoreNames, verifiedCoreReceipts } from "./core-receipts.mjs";
import { isDeepStrictEqual } from "node:util";

export const CONNECTED_TEXT = "Shared PDF caret probe";
export const CONNECTED_AGENT_TEXT = "Shared PDF agent insert";
export const CONNECTED_FILE = "live-chrome-export.pdf";
export const CONNECTED_AGENT_FILE = "live-agent-export.pdf";

const digest = /^[0-9a-f]{64}$/u;

/** 🧾️ Admits only connected verdicts bound to the same staged PDF product and observed browser output. */
export function connectedPdfVerdicts(report, product, exportVerified, agentExportVerified) {
  if (report?.schema !== "semio.pdf.connected-acceptance/v1" || !isDeepStrictEqual(report.product, product)
    || !Object.values(product).length || !Object.values(product).every(hash => digest.test(hash))) {
    throw new Error("The connected evidence does not match the verified staged PDF product");
  }
  const peers = report.joined;
  const rosters = Array.isArray(peers) && peers.length === 2 && peers.every(peer => Array.isArray(peer.peers)
    && peer.peers.length === 2 && peer.peers[0] !== peer.peers[1]);
  const samePair = rosters && [...peers[0].peers].sort().join() === [...peers[1].peers].sort().join();
  const cores = editorCoreNames(product);
  const served = Array.isArray(report.served) && report.served.length === 2 && report.served.every(browser =>
    browser && browser.verified === true && browser.redirected === false && Array.isArray(browser.errors) && browser.errors.length === 0
    && verifiedCoreReceipts(product, cores, browser.served));
  const agent = report.agent;
  const phase = value => typeof value?.head === "string" && digest.test(value.digest) && Array.isArray(value.peerDigests) && value.peerDigests.length === 2 && value.peerDigests.every(hash => hash === value.digest) && Array.isArray(value.peers) && value.peers.length === 2 && value.peers.every(peer => peer === true);
  const native = agent?.pass === true && agent.channel === "shell" && agent.peerChannel === "shell" && agent.audience === "agent" && agent.status === "SUCCEEDED"
    && Array.isArray(agent.principals) && agent.principals.length === 2 && agent.principals.every(id => typeof id === "string" && id.startsWith("agent:") && id.length > 6) && agent.principals[0] !== agent.principals[1]
    && agent.capabilityId === "stdio-pdf.s.stdio.pdf@1.7/*#editor.cmd.insert-text"
    && agent.baseline?.artifactId === report.artifact?.document && agent.before?.headEditId === agent.baseline?.headEditId && agent.after?.artifactId === report.artifact?.document
    && digest.test(agent.initialDigest) && phase(agent.initial) && agent.initial.head === agent.baseline.headEditId && agent.initial.digest === agent.initialDigest && phase(agent.inserted) && phase(agent.undone) && phase(agent.redone) && phase(agent.saved)
    && agent.inserted.head === agent.after.headEditId && agent.inserted.head !== agent.baseline.headEditId && agent.inserted.digest !== agent.initialDigest
    && agent.undone.head === agent.baseline.headEditId && agent.undone.digest !== agent.inserted.digest && agent.redone.head !== agent.undone.head && agent.redone.digest !== agent.undone.digest
    && agent.undo?.members > 0 && Array.isArray(agent.undo.warnings) && agent.undo.warnings.length === 0 && agent.redo?.members > 0 && Array.isArray(agent.redo.warnings) && agent.redo.warnings.length === 0
    && agent.saved.pass === true && agent.saved.format === "artifact:native" && digest.test(agent.saved.sha256) && agent.saved.head === agent.redone.head && agent.saved.digest === agent.redone.digest && agentExportVerified === true;
  const shared = samePair && served && report.pass === true && report.history?.pass === true && native && report.closed === true && report.peerCleanup === true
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
    && chrome.outputPort === "artifact:native" && digest.test(chrome.sha256)
    && chrome.markers?.length === 2 && chrome.markers.includes(CONNECTED_TEXT) && chrome.markers.includes(CONNECTED_AGENT_TEXT);
  return [
    ["authenticated PDF peer sees the pointer on its page", observed(report.pointer)],
    ["authenticated PDF peer pointer disappears after the pointer leaves", observed(report.pointer) && report.pointer.cleared === true],
    ["authenticated PDF peer sees the caret on its text surface", observed(report.caret)],
    ["authenticated PDF peer caret disappears after the text surface blurs", observed(report.caret) && report.caret.cleared === true],
    ["chrome Save runs the native PDF export and both readers verify the edited PDF", exported],
  ].map(([step, pass]) => ({ suite: "connected", step, pass: pass === true }));
}
