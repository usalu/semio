import { expect, test } from "bun:test";
import { readCandidateArtifactHandoff, watchCandidateEvidence } from "./bim-candidate-evidence-watch.ts";

const id = "20261231T170507936Z-67828-zog362";
const pin = (char: string) => char.repeat(64);
const record = {
    status: "candidate-artifacts-ready" as const,
    sourcePin: pin("a"), reportPin: pin("b"), reviewPin: pin("c"), selectionPin: pin("d"),
};
const line = JSON.stringify(record);

function fixture() {
    const controller = new AbortController();
    const started: string[] = [];
    let waits = 0;
    const ports = {
        async readRun() { return { id, pid: 67828, command: "repo ./ticket/bim-lock-continuation.ts args", state: waits ? "finished" : "running", exitCode: 0 }; },
        async readHandoff() { return readCandidateArtifactHandoff("build\n" + line + "\nwrapper done"); },
        async sourcePin() { return record.sourcePin; },
        async selectionPin() { return record.selectionPin; },
        async wait() { waits++; },
        async start(pin: string) { started.push(pin); },
    };
    return { controller, ports, started };
}

test("handoff requires one fully pinned final artifact record", () => {
    expect(readCandidateArtifactHandoff("preface\n" + line + "\n")).toEqual(record);
    expect(() => readCandidateArtifactHandoff(line + "\n" + line)).toThrow("one handoff");
    expect(() => readCandidateArtifactHandoff(line.replace(record.reviewPin, "invalid"))).toThrow("Invalid candidate handoff pins");
});

test("evidence waits for the exact continuation receipt", async () => {
    const { controller, ports, started } = fixture();
    expect(await watchCandidateEvidence(id, controller.signal, ports)).toBe(record.sourcePin);
    expect(started).toEqual([record.sourcePin]);
});

test("failed, replaced and cancelled handoffs cannot launch evidence", async () => {
    for (const change of ["exit", "selection", "source", "cancel", "identity"]) {
        const { controller, ports, started } = fixture();
        if (change === "exit") ports.readRun = async () => ({ id, pid: 67828, command: "repo ./ticket/bim-lock-continuation.ts args", state: "finished", exitCode: 1 });
        if (change === "selection") ports.selectionPin = async () => pin("e");
        if (change === "source") ports.sourcePin = async () => pin("e");
        if (change === "cancel") ports.wait = async () => { controller.abort(new Error("test cancelled")); };
        if (change === "identity") ports.readRun = async () => ({ id, pid: 17, command: "repo ./ticket/bim-lock-continuation.ts args", state: "finished", exitCode: 0 });
        await expect(watchCandidateEvidence(id, controller.signal, ports)).rejects.toThrow();
        expect(started).toEqual([]);
    }
});
