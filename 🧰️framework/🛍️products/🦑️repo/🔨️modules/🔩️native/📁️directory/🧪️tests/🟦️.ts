import { expect, test } from "bun:test";
import { chmod, lstat, mkdir, mkdtemp, rm, symlink } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import cases from "./🔣️.json";
import { directoryModeV1, ensureDirectoryV1, fileModeV1, repairDirectoryV1 } from "../🟦️.ts";

const posix = process.platform !== "win32";
const octal = (text: string): number => parseInt(text, 8);
const modeOf = async (path: string): Promise<number> => (await lstat(path)).mode & 0o777;

for (const row of cases) test(`${row.kind} ${JSON.stringify(row)}`, async () => {
    if (row.kind === "mode") {
        expect(fileModeV1(row.executable!)).toBe(octal(row.file!));
        expect(directoryModeV1).toBe(octal(row.directory!));
        return;
    }
    if (!posix) return;
    const root = await mkdtemp(join(tmpdir(), "repo-directory-mode-"));
    const directory = join(root, "package");
    try {
        await mkdir(directory);
        await chmod(directory, octal(row.before!));
        if (row.kind === "repair") await repairDirectoryV1(directory);
        else await ensureDirectoryV1(directory);
        expect(await modeOf(directory)).toBe(octal(row.after!));
    } finally {
        await chmod(directory, 0o700).catch(() => undefined);
        await rm(root, { recursive: true, force: true });
    }
});

test("creating nested directories leaves every created level usable", async () => {
    const root = await mkdtemp(join(tmpdir(), "repo-directory-mode-"));
    try {
        const leaf = join(root, "a", "b", "c");
        await ensureDirectoryV1(leaf);
        if (posix) for (const level of [join(root, "a"), join(root, "a", "b"), leaf]) expect((await modeOf(level)) & 0o700).toBe(0o700);
    } finally {
        await rm(root, { recursive: true, force: true });
    }
});

test("a link to a directory is never repaired through its pathname", async () => {
    if (!posix) return;
    const root = await mkdtemp(join(tmpdir(), "repo-directory-mode-"));
    const target = join(root, "target"), link = join(root, "link");
    try {
        await mkdir(target);
        await chmod(target, 0o666);
        await symlink(target, link, "dir");
        expect(await repairDirectoryV1(link)).toBe(false);
        expect(await modeOf(target)).toBe(0o666);
    } finally {
        await chmod(target, 0o700).catch(() => undefined);
        await rm(root, { recursive: true, force: true });
    }
});
