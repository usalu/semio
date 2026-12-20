/** 🧪️ Validates the local replica receipt contract and compares its neutral observations with SQLite. */
import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

test("SQLite independently binds local replica readiness to current receipt ownership", () => {
    const db = new Database(":memory:");
    try {
        const statement = db.query(`
            WITH data(j) AS (VALUES(json(?1))),
            fields AS (
                SELECT j, j->>'$.now' AS now, j->>'$.beat.pid' AS pid,
                    j->>'$.beat.startMs' AS born, j->>'$.beat.wallMs' AS seen,
                    j->>'$.birth.startMs' AS kernel_birth, j->>'$.boot.pid' AS boot_pid,
                    j->>'$.boot.child.startedMs' AS child_birth
                FROM data
            ), observations AS (
                SELECT *,
                    coalesce(pid > 0 AND born > 0 AND born <= seen AND now-seen BETWEEN 0 AND 20000
                        AND j->>'$.lock.version'=1 AND j->>'$.beat.version'=1
                        AND j->>'$.beat.phase' IN ('boot','open','run')
                        AND j->>'$.lock.pid'=pid AND j->>'$.lock.startMs'=born
                        AND abs(kernel_birth-born)<=3000, 0) AS daemon,
                    coalesce(j->>'$.gate.version'=1 AND j->>'$.gate.ok'=1
                        AND j->>'$.gate.atMs' BETWEEN 1 AND now
                        AND length(j->>'$.gate.sha256')=64
                        AND (j->>'$.gate.sha256') NOT GLOB '*[^0-9a-f]*', 0) AS staged
                FROM fields
            )
            SELECT daemon, staged,
                coalesce(daemon AND j->>'$.boot.version'=1 AND boot_pid > 0
                    AND now-(j->>'$.boot.wallMs') BETWEEN 0 AND 20000
                    AND j->>'$.beat.parent'=boot_pid AND j->>'$.birth.parent'=boot_pid
                    AND j->>'$.boot.child.pid'=pid AND child_birth BETWEEN 1 AND now
                    AND abs(child_birth-kernel_birth)<=3000
                    AND json_type(j,'$.boot.child.native') IN ('true','false'), 0) AS supervisor,
                CASE WHEN daemon AND j->>'$.marker.pid'=pid AND j->>'$.markerModified' BETWEEN born AND now
                    THEN CASE json_type(j,'$.marker.waiting') WHEN 'true' THEN 'waiting' WHEN 'false' THEN 'ready' ELSE 'unavailable' END
                    ELSE 'unavailable'
                END AS ready
            FROM observations
        `);
        const validate = new Ajv({strict:false}).compile({...schema, $ref:"#/definitions/LocalStatus"});
        for (const row of fixture.cases) {
            const input = {...fixture.base, ...row.patch};
            const found = statement.get(JSON.stringify(input)) as {daemon:number; supervisor:number; ready:string; staged:number};
            const outcome = {daemon:!!found.daemon, supervisor:!!found.supervisor, ready:found.ready, staged:!!found.staged};
            expect(outcome, row.name).toEqual(row.expected);
            const report = {version:1, source:"native", scope:"local", observedAtMs:input.now,
                daemon:outcome.daemon ? {pid:input.beat.pid,startMs:input.beat.startMs,phase:input.beat.phase,beatAgeMs:input.now-input.beat.wallMs} : null,
                supervisor:outcome.supervisor && input.boot ? {pid:input.boot.pid,childStartedMs:input.boot.child.startedMs,native:input.boot.child.native} : null,
                ready:outcome.ready,
                stagedNative:outcome.staged && input.gate ? {sha256:input.gate.sha256,atMs:input.gate.atMs} : null};
            expect(validate(report), JSON.stringify(validate.errors)).toBe(true);
        }
    } finally { db.close(); }
});
