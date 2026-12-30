import { analyzeFrequencyResponse } from "./frequency-response.mjs";

self.onmessage = ({ data: { left, right, sampleRate } }) => {
  try {
    const result = analyzeFrequencyResponse(left, right, sampleRate, (progress) => {
      self.postMessage({ type: "progress", progress });
    });
    self.postMessage({ type: "result", result });
  } catch {
    self.postMessage({ type: "error" });
  }
};
