// 🧪 Independent finite-state oracle for the neutral cursor law, not a Store or Rust execution.
const cases = await Bun.file(new URL("data-validation-cursor-cases.json", import.meta.url)).json();
for (const law of cases) {
    let visited = 0;
    const applicable = [];
    let result;
    for (let boundary = 0; boundary <= law.rules.length; boundary++) {
        if (law.stop?.beforeRule === boundary) {
            if (law.stop.afterFinish && boundary !== law.rules.length) throw new Error(law.id);
            result = law.stop.kind === "cancel" ? "cancelled" : "stale";
            break;
        }
        if (boundary === law.rules.length) {
            result = applicable.length === 0 ? "not-applicable" : applicable.length === 1 ? applicable[0] : "indeterminate";
            break;
        }
        const rule = law.rules[boundary];
        if (rule !== "not-applicable") applicable.push(rule);
        visited++;
    }
    if (result !== law.expected || visited !== law.visited) throw new Error(law.id);
}
console.log("validation cursor abstract law passed:", cases.length);
