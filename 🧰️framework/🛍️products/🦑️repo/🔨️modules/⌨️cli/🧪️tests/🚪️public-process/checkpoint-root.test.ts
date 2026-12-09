import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { deflateSync } from "node:zlib";
import fixture from "./checkpoint-root.json" with { type: "json" };

interface TreeNode { Kind: string; ID: string; Children?: TreeNode[] | null }

function history(root: string, title: string) {
    const dir = join(root, ".git");
    const save = (path: string, data: string | Buffer) => {
        mkdirSync(dirname(path), { recursive: true });
        writeFileSync(path, data);
    };
    const object = (kind: string, content: string) => {
        const bytes = Buffer.concat([Buffer.from(kind + " " + Buffer.byteLength(content) + "\0"), Buffer.from(content)]);
        const hash = createHash("sha1").update(bytes).digest("hex");
        save(join(dir, "objects", hash.slice(0, 2), hash.slice(2)), deflateSync(bytes));
        return hash;
    };
    const who = fixture.author + " " + fixture.unixTime + " +0000";
    const commit = object("commit", "tree " + object("tree", "") + "\nauthor " + who + "\ncommitter " + who + "\n\n" + title + "\n");
    save(join(dir, "refs", "heads", "main"), commit + "\n");
    save(join(dir, "HEAD"), "ref: refs/heads/main\n");
    return commit;
}

test("a workspace reads only checkpoints from its own history", () => {
    const program = process.env.SEMIO_PUBLIC_TEST_REPO ?? Bun.which("repo");
    if (!program) throw Error("Repo launcher required");
    const parent = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "history-"));
    const root = join(parent, "selected");
    try {
        mkdirSync(join(root, ".🧬semio", "🦑️repo"), { recursive: true });
        writeFileSync(join(root, "package.json"), '{"workspaces":[]}');
        writeFileSync(join(root, "📋️project.json"), "{}");
        history(parent, fixture.ancestorTitle);
        const checkpoints = () => {
            const result = Bun.spawnSync([program, "--language=en", "--repo", root, "--json", "tree", "monorepo", "--only-checkpoint"], { cwd: root, timeout: 10000 });
            expect(result.exitCode).toBe(0);
            const ids: string[] = [];
            function visit(node: TreeNode) {
                if (node.Kind === "checkpoint") ids.push(node.ID);
                for (const child of node.Children ?? []) visit(child);
            }
            visit(JSON.parse(result.stdout.toString()));
            return ids;
        };
        expect(checkpoints()).toEqual([]);
        const own = history(root, fixture.selectedTitle);
        expect(checkpoints()).toEqual([own]);
    } finally {
        rmSync(parent, { recursive: true, force: true });
    }
});
