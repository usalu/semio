import { expect, test } from "bun:test";
import { appendFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import { runServeCommandV1 } from "../⌨️command/🟦️.ts";
import { SERVE_POLICY_V1, appendServeEventV1, serveDirectoryV1, type ServeEventV1 } from "../🟦️.ts";
import cases from "./🧫️fixtures/logs-journal.json" with { type: "json" };
import logs from "./🧫️fixtures/logs.json" with { type: "json" };

test("serve logs drains the generation log and exits at the journal terminal phase", async () => {
    const root = mkdtempSync(join(process.env.SEMIO_SERVE_TEST_DIRECTORY ?? tmpdir(), "serve-log-"));
    try {
        using database = new Database(":memory:");
        const oracle = database.query("SELECT value AS line FROM json_each(?1) WHERE value <> '' ORDER BY key");
        for (const row of cases) {
            const directory = serveDirectoryV1(root, row.name);
            mkdirSync(directory, { recursive: true });
            const logFile = join(directory, SERVE_POLICY_V1.logFile);
            const hint = join(root, "unrelated.log");
            writeFileSync(hint, "wrong file\n");
            writeFileSync(logFile, row.initial);
            appendServeEventV1(directory, { kind: "started", atMs: 1000, name: row.name, argv: ["repo"], supervisorPid: 42, logFile: hint });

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

test("serve logs follow preserves complete UTF-8 lines across append and initial-read boundaries", async () => {
    const root = mkdtempSync(join(process.env.SEMIO_SERVE_TEST_DIRECTORY ?? tmpdir(), "serve-stream-"));
    try {
        const fixture = logs.follow;
        const outputOfOracle = () => {
            const decoder = new TextDecoder();
            const decoded = fixture.chunks.map(chunk => decoder.decode(Uint8Array.from(chunk), { stream: true })).join("") + decoder.decode();
            return fixture.initial + decoded.split("\n").filter(Boolean).map(line => line + "\n").join("");
        };
        for (const initialChunks of [0, 1]) {
            const name = "fixture-" + initialChunks;
            const directory = serveDirectoryV1(root, name);
            mkdirSync(directory, { recursive: true });
            const logFile = join(directory, SERVE_POLICY_V1.logFile);
            writeFileSync(logFile, fixture.initial);
            for (const chunk of fixture.chunks.slice(0, initialChunks)) appendFileSync(logFile, Uint8Array.from(chunk));
            appendServeEventV1(directory, { kind: "started", atMs: 1000, name, argv: ["repo"], supervisorPid: 42, logFile });

            let next = initialChunks;
            const output: string[] = [];
            const code = await runServeCommandV1(root, ["logs", name, "--follow"], {
                environment: { SEMIO_LANGUAGE: "en" },
                now: () => 1000,
                alive: (pid) => pid === 42,
                write: (line) => output.push(line),
                sleep: async () => {
                    expect(output).toEqual(["first"]);
                    const chunk = fixture.chunks[next++];
                    expect(chunk).toBeDefined();
                    appendFileSync(logFile, Uint8Array.from(chunk!));
                    if (next === fixture.chunks.length) appendServeEventV1(directory, { kind: "exited", atMs: 1001, code: 0 });
                },
            });
            expect(code).toBe(0);
            expect(next).toBe(fixture.chunks.length);
            expect(output.map(line => line + "\n").join("")).toBe(fixture.output);
            expect(outputOfOracle()).toBe(fixture.output);
        }
    } finally {
        rmSync(root, { recursive: true, force: true });
    }
});
