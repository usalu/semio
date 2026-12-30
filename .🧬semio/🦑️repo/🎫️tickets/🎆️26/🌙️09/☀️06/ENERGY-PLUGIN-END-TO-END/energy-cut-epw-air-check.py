"""🔎 Check EPW wire positions, air guards and workspace lock edges without a build."""
from pathlib import Path
import re,tomllib
cut=Path("/Users/ueli/.l/3f08/c/159c5b290851")
r=Path("✏️s/🔌️plugins/🔋️energy")
epw=r/"🧩️extensions/🌦️epw/🦀️.rs"
snapshot=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw/🏅️standards/🔖️energyplus/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs")
s=snapshot.read_text();segment=s.split("pub fn fields(&self)",1)[1].split("/// 📥️ Builds a record",1)[0]
fields=re.findall(r"&self\.([a-z0-9_]+)",segment)
expected={0:"year",1:"month",2:"day",3:"hour",4:"minute",6:"dry_bulb_temp",7:"dew_point_temp",8:"relative_humidity",9:"atmospheric_pressure",12:"horizontal_infrared_radiation",14:"direct_normal_radiation",15:"diffuse_horizontal_radiation",20:"wind_direction",21:"wind_speed",30:"snow_depth",33:"liquid_precip_depth"}
assert len(fields)==35
for index,name in expected.items():assert fields[index]==name,(index,fields[index],name)
live=epw.read_text();old=(cut/epw).read_text()
assert "weather_record_fields(r.fields())" in live and "weather_record_fields" not in old
for index in expected:assert f"r[{index}]" in live,index
base=r/"🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
weather=base/"🧵️simulation-session/🌦️weather/🦀️.rs";job=base/"🧵️simulation-session/🧵️run-job/🦀️.rs";portable=base/"🧵️simulation-session/🌦️weather/🌧️portable.rs"
assert "mod portable" not in (cut/weather).read_text() and "mod portable" in weather.read_text()
assert "super::weather::portable::PortableWeather" in (cut/job).read_text() and "weather_record_fields" in (cut/portable).read_text()
air=base/"🧬️schema/🧬️mutations/🌬️air-loop"
for path in ["🪺️add-terminal-zone","🪹️remove-terminal-zone","🥀️delete","🍥️change-design-supply-air-flow"]:
 p=air/path/"🔺️diff/🦀️.rs";assert "air_system_designs.iter().any" in p.read_text() and "air_system_designs.iter().any" not in (cut/p).read_text()
model=r/"🔨️modules/⚡️simulation/⚙️engine/🔋️model/🌬️air-system-design/🦀️.rs";assert "self.terminals.len() != air_loop.terminal_zone_ids.len()" in model.read_text() and "self.terminals.len() != air_loop.terminal_zone_ids.len()" not in (cut/model).read_text()
workspace=r/"🗿️artifacts/🔋️model";manifest=tomllib.loads((workspace/"Cargo.toml").read_text());lock=tomllib.loads((workspace/"Cargo.lock").read_text());name="semio-s-artifact-energy-model-editor-file-transfer"
assert name in manifest["workspace"]["dependencies"]
entry=next(p for p in lock["package"] if p["name"]==name)
assert "semio-s-artifact-energy-model-export" in entry["dependencies"] and "semio-s-artifact-energy-model-session" in entry["dependencies"]
print("PASS 35-field EPW order, cut portable mount gap, four air-loop guards, terminal cardinality and declared live lock edges")
