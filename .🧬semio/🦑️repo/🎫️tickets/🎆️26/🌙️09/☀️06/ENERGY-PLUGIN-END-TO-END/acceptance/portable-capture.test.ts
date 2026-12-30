import {expect, test} from "bun:test";
import {blake3} from "@noble/hashes/blake3.js";
import {JSDOM} from "jsdom";
import fixture from "./portable-meters.json";
import {capturedWeatherMatches, clearedWeatherMatches, meterValue} from "./scenarios/05c-portable-weather.ts";

test("the release scenario requires every byte and an identical selected snapshot pin", () => {
  const source = "LOCATION,Zürich Preview,ZH,CHE,TMY,12345,47.38,8.54,1,408\r\n";
  const pack = new TextEncoder().encode("a verified weather snapshot pack");
  const link = {role:"weather",target:{artifactId:"private-station",dialect:{artifactKind:"s.stdio.epw",standard:"energyplus",subset:"*"}},pin:{kind:"snapshot",blob:{hash:Buffer.from(blake3(pack)).toString("hex"),size:pack.length,mediaType:"application/vnd.semio.pack"}}};
  const model = {weatherLink:link,portableWeather:{link,source}};
  expect(capturedWeatherMatches(source, JSON.stringify(model))).toBe(true);
  expect(capturedWeatherMatches(source, JSON.stringify({...model,portableWeather:null}))).toBe(false);
  expect(capturedWeatherMatches(source, JSON.stringify({...model,portableWeather:{link,source:source.trimEnd()}}))).toBe(false);
  expect(capturedWeatherMatches(source, JSON.stringify({...model,weatherLink:{...link,pin:{kind:"head"}}}))).toBe(false);
  expect(capturedWeatherMatches(source, "invalid JSON")).toBe(false);
});

test("cleared weather has neither private source bytes nor a selected link", () => {
  expect(clearedWeatherMatches('{"weatherLink":null,"portableWeather":null}')).toBe(true);
  expect(clearedWeatherMatches('{"weatherLink":null,"portableWeather":{"source":"private data"}}')).toBe(false);
  expect(clearedWeatherMatches('{"weatherLink":{},"portableWeather":null}')).toBe(false);
  expect(clearedWeatherMatches('{"weatherLink":null}')).toBe(false);
  expect(clearedWeatherMatches("null")).toBe(false);
});


test("completed run meters are finite exact thousandths", () => {
  const document = new JSDOM(fixture.html).window.document;
  const region = document.querySelector('[id$="energy-simulation-live-region"]')!;
  const texts = ["heating", "cooling", "facility"].map(id => region.querySelector(`[id$="energy-meter-${id}"]`)!.textContent!);
  const reference = texts.map(text => Math.round(Number(text.split(":")[1]!.trim().split(" ")[0]) * 1000));
  expect(reference).toEqual(fixture.meters);
  expect(texts.map(meterValue)).toEqual(reference);
  for (const text of fixture.invalid) expect(meterValue(text)).toBeNull();
});
