# Native MCP Explicit Null Input

The local native MCP tool planner treated a supplied `null` as an omitted option even though its discovery schema declared a concrete type. A read could therefore execute with the default language or agent after receiving an invalid request. The planner now rejects a null input and names the field before it creates an invocation or opens a child. Omitted options still use their declared defaults. Remote tools continue to reject null under the same schema rule.

The schema was already correct. The language-neutral invocation fixture now includes null language and agent inputs and a valid explicit German language. Exact-source Repo run `20261217T063610729Z-63344-4hoo5b` reproduced the mismatch. The null language input returned a successful status after invoking the fixture child. Repo run `20261217T063635324Z-63687-w5f9yu` passed under a 384 MB reservation. Both null requests returned errors naming the field. The independent child trace showed exactly two invocations, with the expected English default and explicit German environment. Ajv agreed with the native result for all six discovery cases and validated the ordinary structured status responses.

The proof linked the current MCP and wire sources against authenticated retained dependencies. It did not publish or activate an installed generation.
