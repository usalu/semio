import { seasonedAsset } from "../../../../../🔨️modules/🍂️season/🟦️.ts";
import { drawingBench, type DrawingRequest } from "./🟦️.ts";

const answer = drawingBench(seasonedAsset);
globalThis.onmessage = ({ data }: MessageEvent<DrawingRequest>) => {
  const reply = answer(data);
  if (reply !== null) globalThis.postMessage(reply);
};
