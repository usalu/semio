/** 🚪️ semio Norms entry: the gate runs first and alone, the application is a second download. */
import { normsGateProbe, normsGateVerdict, showNormsGateNotice } from "./🔨️modules/🚪️gate/🟦️.ts";
import { showNormsStartFailure } from "./🔨️modules/🚨️start-failure/🟦️.ts";

const root = document.getElementById("root")!;
const verdict = normsGateVerdict(normsGateProbe());
if (verdict !== "open") await showNormsGateNotice(root, verdict);
try {
  (await import("./⚛️app.tsx")).mountNorms(root);
} catch (error) {
  console.error(error);
  root.replaceChildren();
  showNormsStartFailure(root, () => window.location.reload());
}
