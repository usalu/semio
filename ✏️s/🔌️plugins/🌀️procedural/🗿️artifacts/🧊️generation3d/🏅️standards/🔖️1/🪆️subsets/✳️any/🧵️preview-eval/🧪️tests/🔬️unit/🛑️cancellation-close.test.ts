import { expect, test } from "bun:test";

test("preview close retains the owner until cancellation drains", async () => {
  const source = await Bun.file(new URL("../../⏯️tool-run/🦀️.rs", import.meta.url)).text();
  const release = source.slice(source.indexOf("if !self.released {", source.indexOf("fn close_step")), source.indexOf("let released_bytes", source.indexOf("fn close_step")));
  expect(release).toContain("session.cancel_preview_evaluation");
  expect(release.indexOf("session.cancel_preview_evaluation")).toBeLessThan(release.indexOf("link.job_identity = None"));
  expect(source).toContain("self.cancellation_drained");
  expect(source).toContain("session.next_preview_cancellation_demands");
  expect(source).not.toContain("Err(fault) => Ok(fault.code.0 ==");
  expect(source).toContain("Some(step.progress())");
});
