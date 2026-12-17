import { pdfTicketOutputV1 } from "./connected-output.ts";
import { readNativeCallerAuthorityV1 } from "@semio-tech/repo-lib/artifacts";
import { receiveScriptProcessInvocation } from "@semio-tech/process/routing";
import { mkdtemp, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { acceptanceProductsRootV1, verifyManagedPdfProductV1 } from "./acceptance-cut.ts";

/** 🧾 Emits browser acceptance evidence from a verified managed PDF source-cut product. */
await receiveScriptProcessInvocation(process.env, async invocation => {
  const [module, sourceRoot, ...extra] = process.argv.slice(2);
  if (!module || !sourceRoot || extra.length) throw new Error("Provide the absolute managed PDF cut module and the physical source root");
  const { repositoryRoot: root } = readNativeCallerAuthorityV1(invocation.capabilities);
  const product = await verifyManagedPdfProductV1(acceptanceProductsRootV1(root), module, sourceRoot, root, invocation.control.signal);
  if (!product.group) throw new Error("Official PDF acceptance requires the grouped editor product");
  const generated = await pdfTicketOutputV1(invocation, import.meta.dir);
  const directory = await mkdtemp(join(generated, "pdf-proof-"));
  const proof = join(directory, "product.json");
  await writeFile(proof, JSON.stringify({ cut: product.cut, files: product.fingerprint, group: product.group }));
  console.log(proof);
});
