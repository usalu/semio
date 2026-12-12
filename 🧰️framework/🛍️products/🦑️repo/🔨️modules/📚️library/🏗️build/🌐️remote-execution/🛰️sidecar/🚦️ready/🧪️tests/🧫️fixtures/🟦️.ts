import launcherPolicy from"../../../../../../../🚀️launcher/🔖️current/🔣️.json"with{type:"json"};

/** 🩺️ A fake `repo` script that first answers `--version` like a launcher as current as this checkout requires (the readiness loop refuses a binary that does not), then runs `script`.
 * @see ../../../../../../../🚀️launcher/🔖️current/🟦️.ts */
export const currentLauncherScriptV1=(script:string):string=>script.replace(/^#![^\n]*\n/u,shebang=>shebang+`[ "$1" = "--version" ] && { echo "repo launcher ${launcherPolicy.minimumLauncher}"; exit 0; }\n`);
