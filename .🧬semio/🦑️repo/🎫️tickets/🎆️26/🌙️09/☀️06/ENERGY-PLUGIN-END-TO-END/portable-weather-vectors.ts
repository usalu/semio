import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const any = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any";
const fixtures = `${any}/🧪️tests/🧫️fixtures/🧬️mutations/🔋️model`;
const base = JSON.parse(readFileSync(`${fixtures}/🌦️bind-weather-file/✅️binds/📸️snapshot/⬅️before/🔣️.json`, "utf8"));
const law = JSON.parse(readFileSync(`${any}/🧬️schema/📸️snapshot/🌧️portable-weather/🧪️.json`, "utf8"));
const capture = {link: law.link, source: law.source};
const cases = [
  {dir:"✅️captures", mutation:{mutation:"setPortableWeather",weatherLink:law.link,portableWeather:capture}, after:{...base,weatherLink:law.link,portableWeather:capture}, diff:{weatherLink:{kind:"attached",link:law.link},portableWeather:{kind:"attached",capture}}, outcome:{status:"applied",messages:[]}},
  {dir:"⛔️refuses", mutation:{mutation:"setPortableWeather",weatherLink:law.link,portableWeather:{...capture,link:{...law.link,pin:{kind:"head"}}}}, after:base, diff:{}, outcome:{status:"rejected",code:"mutation.invariant",path:["weatherLink"]}},
];
for (const item of cases) for (const [path, value] of Object.entries({"📸️snapshot/⬅️before":base,"🦠️mutation":item.mutation,"📸️snapshot/➡️after":item.after,"🔺️diff":item.diff,"🎯️outcome":item.outcome})) {
  const dir = join(fixtures, "🌧️set-portable-weather", item.dir, path); mkdirSync(dir, {recursive:true}); writeFileSync(join(dir,"🔣️.json"), JSON.stringify(value,null,2)+"\n");
}
