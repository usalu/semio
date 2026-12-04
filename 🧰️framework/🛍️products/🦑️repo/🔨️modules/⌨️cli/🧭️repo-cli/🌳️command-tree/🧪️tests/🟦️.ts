import {expect, test} from "bun:test";
import {spawnSync} from "node:child_process";
import Ajv from "ajv";
import unknown from "./unknown-commands.json";
import commands from "../root.json";
import schema from "../🧬️schema/root.json";

test("the published root command names are unique and have a summary in each offered language", () => {
    expect(new Ajv().validate(schema, commands)).toBe(true);
    expect(new Set(commands.map(row => row.usage.split(" ")[0])).size).toBe(commands.length);
});

test.skipIf(!process.env.SEMIO_TEST_NATIVE_HELP)("the public help lists every native command with its selected summary", () => {
    for (const language of ["en", "de"] as const) {
        const run = spawnSync(process.env.SEMIO_TEST_NATIVE_HELP!, ["--lang=" + language, "--help"], {encoding:"utf8"});
        expect(run.status).toBe(0);
        const lines = run.stdout.split("\n").map(line => line.trim().replace(/ {2,}/g,"\t"));
        for (const command of commands) expect(lines).toContain(command.usage + "\t" + command.summary[language]);
    }
});

test.skipIf(!process.env.SEMIO_TEST_NATIVE_HELP)("domain help follows the selected language across nested commands and aliases", () => {
    const binary = process.env.SEMIO_TEST_NATIVE_HELP!;
    for (const language of ["en", "de"] as const) {
        for (const row of commands.filter(command => command.children)) {
            const parent = row.usage.split(" ")[0]!;
            const run = spawnSync(binary, ["--lang="+language, parent, "--help"], {encoding:"utf8"});
            expect(run.status,parent).toBe(0);
            expect(run.stdout.split("\n")[0]).toBe(row.summary[language]);
            for (const child of row.children ?? []) expect(run.stdout).toContain(child.summary[language]);
        }
        const leaf = spawnSync(binary, ["definition", "tree", "--help","--lang="+language], {encoding:"utf8"});
        expect(leaf.stdout.split("\n")[0]).toBe(commands.find(row=>row.usage==="definition")!.children![0]!.summary[language]);
    }
});

test.skipIf(!process.env.SEMIO_TEST_NATIVE_HELP)("bare domain groups and action language flags use the same language contract", () => {
    const binary = process.env.SEMIO_TEST_NATIVE_HELP!;
    for (const name of ["technology", "sync"]) {
        const run = spawnSync(binary, [name, "--lang=de"], {encoding:"utf8"});
        expect(run.status).toBe(0);
        expect(run.stdout.split("\n")[0]).toBe(commands.find(row=>row.usage.split(" ")[0]===name)!.summary.de);
    }
    const invalid = spawnSync(binary, ["technology","Absent","generate","todos","--lang=unknown"], {encoding:"utf8"});
    expect(invalid.status).toBe(2);
    expect(invalid.stderr).toContain("unknown (en|de)");
});

test.skipIf(!process.env.SEMIO_TEST_NATIVE_HELP)("technology generation advertises its operands and rejects incomplete requests", () => {
    const binary = process.env.SEMIO_TEST_NATIVE_HELP!;
    for (const language of ["en", "de"]) {
        const help = spawnSync(binary, ["--lang="+language, "technology", "--help"], {encoding:"utf8"});
        expect(help.stdout).toContain("<name> generate <docs|requirements|todos>");
        for (const operands of [["Drawing"],["Drawing","generate"],["Drawing","generate","other"]]) {
            const invalid = spawnSync(binary, ["--lang="+language,"technology",...operands], {encoding:"utf8"});
            expect(invalid.status).toBe(2);
            expect(invalid.stdout).toBe("");
            expect(invalid.stderr).toBe(help.stdout);
        }
    }
});

test.skipIf(!process.env.SEMIO_TEST_NATIVE_HELP)("unknown commands refuse an unresolved path even with a trailing help flag",()=>{
 const binary=process.env.SEMIO_TEST_NATIVE_HELP!;
 for(const row of unknown)for(const language of ["en","de"] as const)for(const flag of [[],["--help"],["-h"]]){
  const result=spawnSync(binary,["--lang="+language,...row.args,...flag],{encoding:"utf8"});
  expect(result.status).toBe(1);
  expect(result.stdout).toBe("");
  expect(result.stderr).toContain(row.errors[language]);
 }
});

test.skipIf(!process.env.SEMIO_TEST_NATIVE_HELP)("root help is identical through native formatting flags and action help ignores action operands",()=>{
 const binary=process.env.SEMIO_TEST_NATIVE_HELP!;
 for(const language of ["en","de"] as const){
  const run=(args:string[])=>spawnSync(binary,["--lang="+language,...args],{encoding:"utf8"});
  const root=run(["--help"]),formatted=run(["--format","md","--help"]);
  expect(formatted.status).toBe(0);
  expect(formatted.stdout).toBe(root.stdout);
  const action=run(["ticket","open","--help"]),operand=run(["ticket","open","example","--help"]);
  expect(operand.status).toBe(0);
  expect(operand.stdout).toBe(action.stdout);
 }
});
