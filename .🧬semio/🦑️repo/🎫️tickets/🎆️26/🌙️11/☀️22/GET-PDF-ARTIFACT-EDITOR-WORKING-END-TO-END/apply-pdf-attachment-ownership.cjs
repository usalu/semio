const fs = require("node:fs");
const path = require("node:path");
const [base, generated] = process.argv.slice(2);
const lift = path.join(base, "🔨️modules/⬇️lift/🧭️navigation-and-annotations/🦀️.rs");
const graph = path.join(base, "🧬️schema/🔗️graph-source/🦀️.rs");
const liftSource = fs.readFileSync(lift, "utf8");
const graphSource = fs.readFileSync(graph, "utf8");
const liftStaged = fs.readFileSync(path.join(generated, "attachment-lift-method-candidate.rs"), "utf8");
const graphStaged = fs.readFileSync(path.join(generated, "pdf-role-transfer-stage.rs"), "utf8");
const liftStart = "    pub fn lift_embedded_file(";
const liftEnd = "    /// 🎬 Lifts an action";
const graphStart = "    fn record_role(";
const graphEnd = "    fn record_role_dependencies(";
function segment(source, begin, end, after = 0) {
    const start = source.indexOf(begin, after);
    const stop = source.indexOf(end, start);
    if (start < 0 || stop <= start) throw Error("Source anchors changed");
    return [start, stop, source.slice(start, stop)];
}
const [a, z, originalLift] = segment(liftSource, liftStart, liftEnd);
const [, , candidateLift] = segment(liftStaged, liftStart, liftEnd);
const [i, j, originalRole] = segment(graphSource, graphStart, graphEnd, graphSource.indexOf("impl ObjectSource for GraphSource"));
const [, , candidateRole] = segment(graphStaged, graphStart, graphEnd);
if (!originalLift.includes("self.source.deref(&stream_ref)") ||
    !originalRole.includes("value: role.clone()") ||
    !candidateLift.includes("self.source.inspect(reference, &mut read)") ||
    !candidateRole.includes("store(last, role);")) throw Error("Attachment ownership anchors changed");
fs.writeFileSync(lift, liftSource.slice(0, a) + candidateLift + liftSource.slice(z));
fs.writeFileSync(graph, graphSource.slice(0, i) + candidateRole + graphSource.slice(j));
console.log("Applied the borrowed attachment lift and semantic role transfer.");
