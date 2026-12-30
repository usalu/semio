/** 🧰️ Typechecks the edited packages under the exact warmed browser dependency fingerprints. */
import * as fs from "node:fs";
import { basename, resolve } from "node:path";
const out = "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END/🗑️generated/gmeta";
const roots = ["/Users/ueli/.lp/target-build/wasm32-wasip2/debug/build", "/Users/ueli/.lp/target-build/debug/build"];
const index = new Map<string, {built:string, json:string}>();
const paths = new Set<string>();
for (const root of roots) for (const project of fs.readdirSync(root)) for (const id of fs.readdirSync(root + "/" + project)) {
    const prefix = root + "/" + project + "/" + id;
    const directory = prefix + "/fingerprint";
    const outputs = prefix + "/out";
    if (!fs.existsSync(directory) || !fs.existsSync(outputs)) continue;
    const produced = fs.readdirSync(outputs);
    if (!produced.some(name => /\.(rmeta|dylib)$/.test(name))) continue;
    paths.add(outputs);
    for (const name of fs.readdirSync(directory).filter(name => /^lib-.+\.json$/u.test(name))) {
        const c = name.slice(4, -5);
        const artifact = produced.find(n => n === `lib${c}-${id}.rmeta` || n === `lib${c}-${id}.dylib`);
        if (!artifact) continue;
        const fingerprint = fs.readFileSync(directory + "/" + name.slice(0, -5), "utf8").trim();
        if (!/^[a-f0-9]{16}$/u.test(fingerprint)) throw Error(fingerprint);
        index.set(fingerprint, { built: outputs + "/" + artifact, json: directory + "/" + name });
    }
}
fs.mkdirSync(out, { recursive: true });
const built = new Map<string,string>();
const sources = [["examples","✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🌲️hexagonal-cut-concrete-forest-left/🦀️.rs"],["commands","✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🦀️.rs"],["commands-dispatch","✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧬️dispatch/🦀️.rs"],["panels","✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🦀️.rs"],["editor","✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs"]];
for (const [component, source] of sources) {
    const name = "semio_s_artifact_lowpoly_lowpoly_" + component.replaceAll("-","_");
    const previous = [...index.values()].find(record => record.built.startsWith(roots[0] + "/") && basename(record.built).startsWith("lib" + name + "-"));
    if (!previous) throw Error("missing previous artifact for " + name);
    const dependencies: string[] = [];
    const fingerprints = fs.readFileSync(previous.json,"utf8");
    for (const [_, alias, numeric] of fingerprints.matchAll(/\[[0-9]+,"([A-Za-z0-9_]+)",(?:false|true),([0-9]+)\]/gu)) {
        if (alias === "build_script_build") continue;
        const digest = Buffer.alloc(8);
        digest.writeBigUInt64LE(BigInt(numeric));
        const path = index.get(digest.toString("hex"))?.built;
        const input = built.get(alias) ?? path;
        if (!input) throw Error(name + " missing " + alias + " " + digest.toString("hex"));
        dependencies.push("--extern", alias + "=" + input);
    }
    const example = "semio_s_artifact_lowpoly_lowpoly_examples";
    if (["commands", "panels"].includes(component)) dependencies.push("--extern", example + "=" + built.get(example));
    const artifact = out + "/lib" + name + ".rmeta";
    const args = out + "/" + component + ".args";
    fs.writeFileSync(args, [
        "--edition=2021", "--target=wasm32-wasip2", "--crate-type=rlib", "--emit=metadata",
        "--crate-name", name, "-Cmetadata=lowpoly-catalogue-check", "-o", artifact,
        "-Ldependency=" + out, ...[...paths].map(path => "-Ldependency=" + path), ...dependencies, resolve(source)
    ].join("\n") + "\n");
    built.set(name, artifact);
    console.log(component, dependencies.length / 2, "direct inputs");
}
