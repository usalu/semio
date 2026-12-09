import { expect, test } from "bun:test";
import ts from "typescript";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import fixture from "./tree-definitions.json" with { type: "json" };

interface Node {
    Kind: string;
    ID: string;
    Label: string;
    Data: { startLine: number; endLine: number } | null;
    Children: Node[] | null;
}

function definitions(node: Node): Node[] {
    return [...(node.Kind === "definition" ? [node] : []), ...(node.Children ?? []).flatMap(definitions)];
}

test("the public tree exposes every definition and its source range", () => {
    const binary = process.env.SEMIO_PUBLIC_TEST_REPO ?? Bun.which("repo");
    if (!binary) throw Error("Repo launcher required");
    const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "tree-defs-"));
    try {
        mkdirSync(join(root, ".🧬semio", "🦑️repo"), { recursive: true });
        writeFileSync(join(root, "package.json"), '{"workspaces":[]}');
        writeFileSync(join(root, "📋️project.json"), "{}");
        const content = fixture.lines.join("\n") + "\n";
        writeFileSync(join(root, fixture.file), content);
        const file = ts.createSourceFile(fixture.file, content, ts.ScriptTarget.Latest, true);
        const ranges = Object.fromEntries(file.statements.filter(ts.isFunctionDeclaration).map(fn => [
            fn.name!.text, [fn.getStart(file), fn.getEnd()].map(pos => file.getLineAndCharacterOfPosition(pos).line + 1),
        ]));
        expect(ranges).toEqual(fixture.definitions);
        const run = Bun.spawnSync([binary, "--language=en", "--repo", root, "--json", "tree", "monorepo", "--only-definition"], { cwd: root, timeout: 10000 });
        expect(run.exitCode).toBe(0);
        const found = definitions(JSON.parse(run.stdout.toString()));
        expect(Object.fromEntries(found.map(n => [n.Label, [n.Data!.startLine, n.Data!.endLine]]))).toEqual(ranges);
        expect(new Set(found.map(n => n.ID)).size).toBe(found.length);
        expect(found.every(n => n.ID.length > 0)).toBe(true);
        const nested = Bun.spawnSync([binary, "--language=en", "--repo", root, "--json", "tree", "monorepo", "--only-definition", "--only-section"], { cwd: root, timeout: 10000 });
        expect(nested.exitCode).toBe(0);
        const parents: Record<string, string[]> = {};
        function visit(node: Node, ancestors: string[]) {
            if (node.Kind === "definition") parents[node.Label] = ancestors;
            const path = node.Kind === "section" ? [...ancestors, node.Label] : ancestors;
            for (const child of node.Children ?? []) visit(child, path);
        }
        visit(JSON.parse(nested.stdout.toString()), []);
        expect(parents).toEqual(fixture.sections);

    } finally {
        rmSync(root, { force: true, recursive: true });
    }
});
