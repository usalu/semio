const fs = require("node:fs");
const protobuf = require("protobufjs/minimal");
const fixture = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
for (const name of ["identity", "member"]) {
  const group = fixture[name];
  for (const row of group.cases) {
    const encoded = Array.from(protobuf.Writer.create().uint32(row.length).finish());
    if (JSON.stringify(encoded) !== JSON.stringify(row.varint)) throw new Error(name + " varint mismatch");
    if ((row.length <= group.maximum) !== row.admitted) throw new Error(name + " bound mismatch");
  }
}
console.log("protobufjs independently confirmed all fixture varints and bounds");
