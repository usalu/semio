import { analyzeBinauralCorrelation } from "./binaural-correlation.mjs";
import { analyzeFrequencyResponse } from "./frequency-response.mjs";

self.onmessage = ({ data: { kind, left, right, sampleRate, onsetSeconds } }) => {
  try {
    const progress = (progress) => self.postMessage({ type: "progress", progress });
    const result = kind === "correlation"
      ? analyzeBinauralCorrelation(left, right, sampleRate, onsetSeconds, progress)
      : analyzeFrequencyResponse(left, right, sampleRate, progress);
    self.postMessage({ type: "result", result });
  } catch {
    self.postMessage({ type: "error" });
  }
};
