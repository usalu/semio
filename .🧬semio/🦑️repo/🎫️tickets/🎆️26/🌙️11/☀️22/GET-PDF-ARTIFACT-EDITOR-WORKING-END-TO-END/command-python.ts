/** 🐍 Runs PDF oracles with the repository-managed Python or the caller's native environment. */
export const python = process.env.PDF_ACCEPTANCE_PYTHON
  ? [process.env.PDF_ACCEPTANCE_PYTHON, "-I"]
  : ["repo", "tools", "exec", "--light", "uv", "--", "run", "--no-project", "--with", "pymupdf==1.26.7", "--with", "pypdf[crypto]", "--with", "fonttools", "python", "-I"];
