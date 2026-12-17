import { expect, test } from "bun:test";
import { appendFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import { runServeCommandV1 } from "../⌨️command/🟦️.ts";
import { appendServeEventV1, serveDirectoryV1, type ServeEventV1 } from "../🟦️.ts";
import cases from "./🧫️fixtures/logs-journal.json" with { type: "json" };

test("serve logs drains the journal-selected file and exits at a terminal phase", async () => {
    const root = mkdtempSync(join(process.env.SEMIO_SERVE_TEST_DIRECTORY ?? tmpdir(), "serve-log-"));
    try {
        using database = new Database(":memory:");
        const oracle = database.query("SELECT value AS line FROM json_each(?1) WHERE value <> '' ORDER BY key");
        for (const row of cases) {
            const directory = serveDirectoryV1(root, row.name);
            mkdirSync(directory, { recursive: true });
            const logFile = join(directory, "selected.log");
            writeFileSync(join(directory, "output.log"), "wrong file\n");
            writeFileSync(logFile, row.initial);
            appendServeEventV1(directory, { kind: "started", atMs: 1000, name: row.name, argv: ["repo"], supervisorPid: 42, logFile });

            let polls = 0;
            const output: string[] = [];
            const code = await runServeCommandV1(root, ["logs", row.name, "--follow"], {
                environment: { SEMIO_LANGUAGE: "en" },
                now: () => 1000,
                alive: (pid) => pid === 42,
                write: (line) => output.push(line),
                sleep: async () => {
                    expect(++polls).toBe(1);
                    appendFileSync(logFile, row.append);
                    for (const event of row.events) appendServeEventV1(directory, event as ServeEventV1);
                },
            });
            expect(code, row.name).toBe(0);
            expect(polls, row.name).toBe(1);
            expect(output, row.name).toEqual(row.output);
            expect(oracle.all(JSON.stringify((row.initial + row.append).split("\n")))).toEqual(row.output.map((line) => ({ line })));
        }
    } finally {
        rmSync(root, { recursive: true, force: true });
    }
});
