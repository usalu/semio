import base from "/Users/ueli/norms-web/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts";
const home = "/Users/ueli/Documents/semio/package.json";
export default { ...base, plugins: [...(base.plugins ?? []), { name: "installed-elsewhere", async resolveId(id, importer, options) { if (/^[./\0]|^virtual:|^node:/.test(id)) return null; const next = { ...options, skipSelf: true }; return (await this.resolve(id, importer, next)) ?? this.resolve(id, home, next); } }] };
