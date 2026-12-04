import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import MarkdownIt from "markdown-it";
import {spawnSync} from "node:child_process";
import {mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
import fixture from "./todos.json";
import documents from "./documents.json";

test.skipIf(!process.env.SEMIO_TEST_NATIVE_HELP || !process.env.SEMIO_TEST_ARTIFACT_DIR)("the public Rust verb publishes the selected technology's todo document", () => {
    const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!, "td-"));
    const db = new Database(":memory:");
    try {
        for (const [file, content] of Object.entries(fixture.files)) {
            mkdirSync(dirname(join(root,file)), {recursive:true});
            writeFileSync(join(root,file),content);
        }
        const run = (technology:string, flags:string[] = []) => spawnSync(process.env.SEMIO_TEST_NATIVE_HELP!, ["--repo",root,...flags,"technology",technology,"generate","todos"], {encoding:"utf8"});
        const result = run(fixture.technology);
        expect(result.status,result.stderr).toBe(0);
        const text = readFileSync(join(root,"draw/TODOS.md"),"utf8");
        expect(text.startsWith("# 🔳 TODOs\n")).toBe(true);
        const rows = [...text.matchAll(/\n## \[([^\]]+)\]\(repo:\/\/file\/([^\n)]+)\)\n\n### TODO: ([^\n]+)\n([^\n]+)\n/g)];
        const expected = db.query<{path:string; title:string; description:string},[string]>("SELECT json_extract(value,'$[0]') path,json_extract(value,'$[1]') title,json_extract(value,'$[2]') description FROM json_each(?) ORDER BY key").all(JSON.stringify(fixture.expected));
        expect(rows.map(([,path,,title,description])=>({path,title,description}))).toEqual(expected);
        expect(run(fixture.technology).status).toBe(0);
        expect(readFileSync(join(root,"draw/TODOS.md"),"utf8")).toBe(text);
        const prior = "previous document\n";
        writeFileSync(join(root,"draw/TODOS.md"),prior);
        const expired = run(fixture.technology, ["--timeout","1ns"]);
        expect(expired.status).toBe(1);
        expect(expired.stderr).toMatch(/Timeout|Zeitlimit/);
        expect(readFileSync(join(root,"draw/TODOS.md"),"utf8")).toBe(prior);
        expect(run("Absent").status).toBe(1);
    } finally { db.close(); rmSync(root,{recursive:true,force:true}); }
});


test.skipIf(!process.env.SEMIO_TEST_NATIVE_HELP || !process.env.SEMIO_TEST_ARTIFACT_DIR)("documentation and requirements preserve the technology, bundle, folder and source hierarchy", () => {
    const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!, "doc-"));
    const db = new Database(":memory:");
    try {
        for (const [file, content] of Object.entries(documents.files)) {
            mkdirSync(dirname(join(root, file)), {recursive:true});
            writeFileSync(join(root, file), content);
        }
        for (const [kind, [destination, ...entries]] of Object.entries(documents.outputs)) {
            const result = spawnSync(process.env.SEMIO_TEST_NATIVE_HELP!, ["--repo",root,"technology","Drawing","generate",kind], {encoding:"utf8"});
            expect(result.status,result.stderr).toBe(0);
            const text = readFileSync(join(root,"draw",destination), "utf8");
            const readme = documents.files["draw/README.md"];
            const tokens = new MarkdownIt().parse(readme, {}).filter(token => token.type === "heading_open" && token.tag === "h1" && token.map);
            const line = readme.split("\n");
            const heading = tokens.findIndex(token => line[token.map![0]]!.endsWith(kind === "docs" ? "Docs" : "Requirements"));
            const selected = line.slice(tokens[heading]!.map![1], tokens[heading + 1]?.map?.[0]).join("\n").trim();
            expect(text.split(/^## \[/m)[1]!.split(")\n\n")[1]!.trim()).toBe(selected);
            const sections = text.split(/^## \[/m).slice(1);
            const expected = db.query("SELECT value FROM json_each(?) ORDER BY key").all(JSON.stringify(entries)).map(row => (row as {value:string}).value);
            expect(sections.map(section => section.split("\n\n")[1]?.split("\n")[0])).toEqual(expected);
            expect(sections.map(section => section.match(/\]\(repo:\/\/([^/]+)\//)?.[1])).toEqual(["technology","bundle","folder","bundle","file","section","definition","file","definition"]);
        }
    } finally { db.close(); rmSync(root,{recursive:true,force:true}); }
});
