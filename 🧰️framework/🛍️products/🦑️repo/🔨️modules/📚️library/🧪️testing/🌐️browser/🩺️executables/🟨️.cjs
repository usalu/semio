module.exports = async function verifyBrowserExecutables(load, moduleName, names) {
  const {registry: {registry}} = load(moduleName);
  const fs = load("node:fs");
  for (const name of names) {
    const executable = registry.findExecutable(name);
    if (!executable) throw Object.assign(Error(["failed", "testing.browser.missing-executable", JSON.stringify({ name })].join(" ")), { name: "RepoError", code: "failed", key: "testing.browser.missing-executable", values: Object.freeze({ name }) });
    fs.accessSync(executable.executablePathOrDie("javascript"), fs.constants.X_OK);
    await executable._validateHostRequirements("javascript");
  }
};
