import { relative, resolve, isAbsolute, sep } from "node:path";
import { readNativeCallerAuthorityV1 } from "@semio-tech/repo-lib/artifacts";
import { receiveScriptProcessInvocation, requireIssuedScriptInvocationV1 } from "@semio-tech/process/routing";

/** 🔎️ Confirms that the selected script runs under the retained repository and its issued original caller. */
await receiveScriptProcessInvocation(process.env, async invocation => {
  requireIssuedScriptInvocationV1(invocation);
  const authority = readNativeCallerAuthorityV1(invocation.capabilities);
  const { repositoryRoot, codeRoot } = authority;
  const under = (path: string) => {
    const part = relative(codeRoot, resolve(path));
    return part !== ".." && !part.startsWith(".." + sep) && !isAbsolute(part);
  };
  if (repositoryRoot === codeRoot || !under(process.cwd()) || !under(import.meta.path)) throw Error("Exact retained exec implementation required");
  console.log(JSON.stringify({ kind: "accepted-retained-exec", repositoryRoot, codeRoot }));
});
