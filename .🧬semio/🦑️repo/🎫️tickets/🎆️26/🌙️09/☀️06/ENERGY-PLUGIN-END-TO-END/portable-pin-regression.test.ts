import {expect, test} from "bun:test";
import {blake3} from "@noble/hashes/blake3.js";
import {capturedWeatherMatches} from "./acceptance/scenarios/05c-portable-weather.ts";
import {naturalBindV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📥️open-and-bind/🟦️.ts";

test("the browser bind preserves the declared portable capture action", () => {
  const bind = naturalBindV1({bindAction: "select-weather-file", captureAction: "capture-portable-weather", extensions: ".epw"});
  expect(bind).toMatchObject({action: "select-weather-file", captureAction: "capture-portable-weather", extensions: [".epw"]});
});

test("equal exported links do not prove an unrelated snapshot pin", () => {
  const bytes = new TextEncoder().encode("producer snapshot Pack fixture");
  const expected = {artifactId: "kept-epw", hash: Buffer.from(blake3(bytes)).toString("hex"), size: bytes.length};
  const source = "LOCATION,fixture\r\n";
  const link = {role: "weather", target: {artifactId: "wrong-epw", dialect: {artifactKind: "s.stdio.epw", standard: "energyplus", subset: "*"}}, pin: {kind: "snapshot", blob: {hash: "0".repeat(64), size: 1, mediaType: "application/vnd.semio.pack"}}};
  const actual = {weatherLink: link, portableWeather: {link, source}};
  expect(capturedWeatherMatches(source, JSON.stringify(actual), expected)).toBe(false);
  const kept = {...link, target: {...link.target, artifactId: expected.artifactId}, pin: {...link.pin, blob: {...link.pin.blob, hash: expected.hash, size: expected.size}}};
  expect(capturedWeatherMatches(source, JSON.stringify({weatherLink: kept, portableWeather: {link: kept, source}}), expected)).toBe(true);
});
