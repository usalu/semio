import { constants } from "node:fs";
import { mkdir, open } from "node:fs/promises";
import { dirname } from "node:path";

/** 📁️ The only mode a directory is ever materialised with: owner read, write and execute, whatever a peer, a umask or an observation reported. */
export const directoryModeV1 = 0o755;

/** 📄️ The only modes a file is ever materialised with: the executable bit is the whole of the mode that travels. */
export const fileModeV1 = (executable: boolean): number => executable ? 0o755 : 0o644;

/** 🔎️ Whether a mode read from a directory keeps owner read, write and execute, without which nothing below it can be opened. */
export const directoryUsableV1 = (mode: number): boolean => (mode & 0o700) === 0o700;

/** 🩹️ Gives a directory its owner bits back through a descriptor that proved it a directory, never through a pathname that a link could redirect. Returns whether the mode was repaired. */
export async function repairDirectoryV1(path: string): Promise<boolean> {
    if (process.platform === "win32") return false;
    const handle = await open(path, constants.O_RDONLY | constants.O_DIRECTORY | (constants.O_NOFOLLOW ?? 0)).catch(() => undefined);
    if (handle === undefined) return false;
    try {
        const held = await handle.stat();
        if (!held.isDirectory() || directoryUsableV1(held.mode)) return false;
        await handle.chmod((held.mode & 0o7000) | directoryModeV1);
        return true;
    } catch {
        return false;
    } finally {
        await handle.close();
    }
}

/** 🏗️ Creates a directory with all its missing ancestors and repairs every directory on the way that lacks the owner bits, so a directory that arrives from a peer, a Windows share or a restrictive umask is never left unusable. */
export async function ensureDirectoryV1(path: string): Promise<void> {
    const first = await mkdir(path, { recursive: true, mode: directoryModeV1 });
    const chain: string[] = [];
    for (let current = path; first !== undefined && current.length >= first.length && current.startsWith(first); current = dirname(current)) {
        chain.push(current);
        if (current === first || dirname(current) === current) break;
    }
    if (first === undefined) chain.push(path);
    for (const directory of chain.reverse()) await repairDirectoryV1(directory);
}

