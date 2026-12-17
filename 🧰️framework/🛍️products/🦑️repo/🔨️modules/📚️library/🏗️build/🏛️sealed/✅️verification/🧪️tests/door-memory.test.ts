import {expect, test} from "bun:test";
import {existsSync, mkdtempSync, readFileSync, rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {loadCheckOfSnapshotV1} from "../../📤️promotion/🟦️.ts";
import {sealedPolicyV1} from "../../🟦️.ts";
import cases from "./door-memory.json";

for(const row of cases) test(row.name, async () => {
    const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "door-"));
    const trace = join(root, "trace");
    try {
        const fixture = JSON.stringify({role: row.role, failure: row.failure, trace});
        const loader = 'import {appendFileSync} from "node:fs";' + 'const fixture = ' + fixture + ';' + `
            if(!process.argv.includes("--semio-role=door")) {
                appendFileSync(fixture.trace, "canary\\n");
                console.log(JSON.stringify({check:"loaded", role:fixture.role, matches:true}));
                process.exit(0);
            }
            const kind = process.argv.includes("leases") ? "leases" : "capacity";
            appendFileSync(fixture.trace, "start:" + kind + "\\n");
            await Bun.sleep(125);
            appendFileSync(fixture.trace, "end:" + kind + "\\n");
            process.exit(kind === fixture.failure ? 7 : 0);
        `;
        const phase = new AbortController();
        if(row.cancelled) phase.abort();
        const result = await loadCheckOfSnapshotV1(root, "{}", "0".repeat(64), loader, {SEMIO_LANGUAGE:"en"}, sealedPolicyV1, phase.signal);
        expect(result.ok).toBe(row.accepted);
        expect(existsSync(trace) ? readFileSync(trace, "utf8").trim().split("\n") : []).toEqual(row.trace);
        if(!result.ok && row.failure) expect(result.rows[0]?.message).toContain(row.failure + " status");
        if(row.cancelled) expect(result).toMatchObject({ok:false, transient:true});
    } finally {
        rmSync(root, {recursive:true, force:true});
    }
});
