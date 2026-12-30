import { expect, test } from "bun:test";
const source = await Bun.file(new URL("../flow-acceptance.ts", import.meta.url)).text();
test("the Note diagnostic verifies and rechecks the candidate without issuing an acceptance proof", () => {
 const block = source.split("async function diagnoseNoteCandidate(")[1]!.split("/** 📱️")[0]!;
 expect(block).toContain("readSitePromotionCandidateV1(candidate, receiptSha256)");
 expect(block).toContain("admitCandidateComponents(server.origin, checked.release, files)");
 expect(block).toContain("await receiptHash() === receiptSha256");
 expect(block).not.toContain("writeRunnableProofV1");
 expect(block).not.toContain("accepted-candidate");
 expect(block).toContain("watchPageErrors(page)");
 expect(block).toContain("watchSiteRequests(page, server.origin, checked.release)");
});
