const fs = require("fs");
const Ajv = require("ajv");
const root = "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const schema = JSON.parse(fs.readFileSync(`${root}/🎭️modes/🎨️paint/🪟️windows/🖼️uv/🎚️config/🧬️schema/🔣️.json`));
const fixture = JSON.parse(fs.readFileSync(`${root}/🧪️tests/🔌️mounted/uv-window.json`));
const check = new Ajv().compile(schema);
for (const item of Object.values(fixture)) {
    const state = { cameraX: item.camera.x, cameraY: item.camera.y, zoom: item.camera.zoom, hasCamera: true, fitRevision: 1, checker: false, stretch: false, pixelSnap: false, selectIsland: false, scaleAxes: false, moveU: 0, moveV: 0, angle: 0, scaleU: 1, scaleV: 1, modelSource: "" };
    if (!check(state) || !check({ ...state, checker: true, moveU: 0.25 }) || check({ ...state, zoom: 0 }) || check({ ...state, scaleU: 0 }) || check({ ...state, fitRevision: 4294967296 })) throw new Error("UV schema mismatch");
}
console.log("AJV verified both UV windows and invalid boundaries");
