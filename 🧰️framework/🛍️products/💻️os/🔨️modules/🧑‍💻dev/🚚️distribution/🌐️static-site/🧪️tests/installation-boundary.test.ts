import { expect, test } from "bun:test";
import { lstat, mkdir, mkdtemp, readFile, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { installPreparedStaticSiteV1, prepareStaticSiteInstallationV1, recoverStaticSite } from "../📤️installation/🟦️.ts";
import fixture from "./🧫️fixtures/installation-boundary.json" with { type: "json" };

async function put(root: string, path: string, text: string): Promise<void> {
  const file = join(root, path);
  await mkdir(dirname(file), { recursive: true });
  await writeFile(file, text);
}

for (const operation of ["add", "remove"] as const) {
  for (const phase of ["install", "recover"] as const) {
    for (const obstacle of ["file", "symlink"] as const) {
      test(`${phase} refuses ${operation} through an ancestor that is a ${obstacle}`, async () => {
        const root = await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "site-install-root-"));
        const checkout = join(root, "checkout"), outside = join(root, "outside");
        const plan = { add: [fixture.localPath], remove: [fixture.localPath] };
        plan[operation].push(fixture.descendant);
        try {
          const { work, staged } = await prepareStaticSiteInstallationV1(checkout);
          const journal = join(work, "journal.json");
          await put(checkout, fixture.localPath, fixture.before);
          await put(outside, fixture.outsidePath, fixture.outside);
          const blocked = join(checkout, fixture.blockedRoot);
          if (obstacle === "file") await writeFile(blocked, fixture.outside);
          else {
            try { await symlink(outside, blocked, "dir"); }
            catch (error) {
              const { code } = error as NodeJS.ErrnoException;
              if (process.platform !== "win32" || (code !== "EPERM" && code !== "EACCES")) throw error;
              try { await symlink(outside, blocked, "junction"); }
              catch (junctionError) {
                const junctionCode = (junctionError as NodeJS.ErrnoException).code;
                if (junctionCode === "EPERM" || junctionCode === "EACCES") return;
                throw junctionError;
              }
            }
          }
          if (phase === "install") {
            await put(staged, fixture.localPath, fixture.after);
            if (operation === "add") {
              await put(staged, fixture.descendant, fixture.incoming);
              await rm(join(outside, fixture.outsidePath));
            }
            await expect(installPreparedStaticSiteV1(checkout, plan)).rejects.toThrow(fixture.error);
            await expect(lstat(journal)).rejects.toMatchObject({ code: "ENOENT" });
            await expect(lstat(journal + ".pending")).rejects.toMatchObject({ code: "ENOENT" });
          } else {
            await put(work, "journal.json", JSON.stringify(plan));
            await put(join(work, "old"), fixture.localPath, fixture.after);
            if (operation === "remove") await put(join(work, "old"), fixture.descendant, fixture.incoming);
            await expect(recoverStaticSite(checkout)).rejects.toThrow(fixture.error);
            expect(await readFile(journal, "utf8")).toBe(JSON.stringify(plan));
          }
          expect(await readFile(join(checkout, fixture.localPath), "utf8")).toBe(fixture.before);
          const outsideFile = join(outside, fixture.outsidePath);
          if (phase === "install" && operation === "add") await expect(lstat(outsideFile)).rejects.toMatchObject({ code: "ENOENT" });
          else expect(await readFile(outsideFile, "utf8")).toBe(fixture.outside);
        } finally {
          await rm(root, { recursive: true, force: true });
        }
      });
    }
  }
}
