import { createSpecularAnalysis } from "./specular-analysis.mjs";

self.onmessage = ({ data }) => {
  try {
    const analysis = createSpecularAnalysis(data);
    let progress;
    do {
      progress = analysis.step();
      self.postMessage(progress);
    } while (!progress.result);
  } catch {
    self.postMessage({ error: "failed" });
  }
};
