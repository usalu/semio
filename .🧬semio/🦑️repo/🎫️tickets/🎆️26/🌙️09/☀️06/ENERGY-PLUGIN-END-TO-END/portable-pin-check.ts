import {blake3} from "@noble/hashes/blake3.js";
import {capturedWeatherMatches} from "./acceptance/scenarios/05c-portable-weather.ts";

export type ProducerPackEvidence = Readonly<{artifactId: string; revision: bigint; pack: Uint8Array}>;

export function capturedWeatherMatchesProducer(source: string, exported: string, evidence: ProducerPackEvidence): boolean {
  if (!evidence.artifactId || evidence.revision < 0n || evidence.pack.byteLength === 0 || !capturedWeatherMatches(source, exported)) return false;
  const model = JSON.parse(exported) as {portableWeather: {link: {target: {artifactId: string}; pin: {blob: {hash: string; size: number}}}}};
  const {target, pin} = model.portableWeather.link;
  const digest = Buffer.from(blake3(evidence.pack)).toString("hex");
  return target.artifactId === evidence.artifactId && pin.blob.size === evidence.pack.byteLength && pin.blob.hash === digest;
}
