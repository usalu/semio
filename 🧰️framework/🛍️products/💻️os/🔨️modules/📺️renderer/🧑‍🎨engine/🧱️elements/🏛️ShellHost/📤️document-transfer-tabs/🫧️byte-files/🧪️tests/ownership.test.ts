import { expect, it, vi } from "vitest";
import { keepRestoredArchiveFilesV1 } from "../🟦️.ts";
import cases from "./ownership.json";

it.each(cases)("releases the temporary holder only after browser publication ($result)", async row => {
  const task = new AbortController();
  const release = vi.fn(async () => {});
  const hashes = new Set(["image"]);
  const keep = vi.fn(async () => {
    expect(release).not.toHaveBeenCalled();
    if (row.result === "cancelled") task.abort();
    if (row.result === "failed") throw new Error("unavailable");
    return row.result === "missing" ? null : "drawing";
  });
  const result = keepRestoredArchiveFilesV1({ holder: "source", release, value: { contentHashes: hashes } }, task.signal, keep);
  if (row.result === "failed" || row.result === "cancelled") await expect(result).rejects.toThrow();
  else await expect(result).resolves.toBe(row.release ? "drawing" : null);
  expect(keep).toHaveBeenCalledWith({ holder: "source", hashes });
  expect(release).toHaveBeenCalledTimes(Number(row.release));
});
