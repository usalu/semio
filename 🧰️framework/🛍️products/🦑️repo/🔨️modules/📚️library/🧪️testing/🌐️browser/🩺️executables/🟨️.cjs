module.exports = async function verifyBrowserExecutables(load, moduleName, names) {
  const {registry: {registry}} = load(moduleName);
  const fs = load("node:fs");
  for (const name of names) {
    const executable = registry.findExecutable(name);
    if (!executable) throw Error("Missing browser executable: " + name);
    fs.accessSync(executable.executablePathOrDie("javascript"), fs.constants.X_OK);
    await executable._validateHostRequirements("javascript");
  }
};
