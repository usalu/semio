import {expect, test} from "bun:test";
import {blake3} from "@noble/hashes/blake3.js";
import {capturedWeatherMatchesProducer} from "./portable-pin-check.ts";

test("checks the producer identity and Pack rather than agreement of the two links", () => {
  const source = "LOCATION,fixture\r\n";
  const pack = new TextEncoder().encode("owned producer snapshot Pack");
  const evidence = {artifactId: "epw-1", revision: 3n, pack};
  const link = {role: "weather", target: {artifactId: evidence.artifactId, dialect: {artifactKind: "s.stdio.epw", standard: "energyplus", subset: "*"}}, pin: {kind: "snapshot", blob: {hash: Buffer.from(blake3(pack)).toString("hex"), size: pack.length, mediaType: "application/vnd.semio.pack"}}};
  const model = (item: typeof link) => JSON.stringify({weatherLink: item, portableWeather: {link: item, source}});
  expect(capturedWeatherMatchesProducer(source, model(link), evidence)).toBe(true);
  for (const changed of [
    {...link, target: {...link.target, artifactId: "other"}},
    {...link, pin: {...link.pin, blob: {...link.pin.blob, hash: "0".repeat(64)}}},
    {...link, pin: {...link.pin, blob: {...link.pin.blob, size: 1}}},
  ]) expect(capturedWeatherMatchesProducer(source, model(changed), evidence)).toBe(false);
  expect(capturedWeatherMatchesProducer(source, model(link), {...evidence, pack: new Uint8Array()})).toBe(false);
  expect(capturedWeatherMatchesProducer(source, model(link), {...evidence, revision: -1n})).toBe(false);
  expect(capturedWeatherMatchesProducer(source + "x", model(link), evidence)).toBe(false);
});
