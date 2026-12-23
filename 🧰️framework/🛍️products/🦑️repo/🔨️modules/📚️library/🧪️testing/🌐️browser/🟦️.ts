import schema from "./🧬️schema/🔣️.json" with {type: "json"};
const policy=schema.definitions.Policy.const;

/** 🎭️ The browser tool selected by repository acceptance runners. */
export const PLAYWRIGHT_MODULE_SPECIFIER=policy.moduleSpecifier;

/** 🧠️ The launch arguments with the script heap of every page bounded (`scriptHeapMegabytes` of the policy), so a leaking page ends itself and never the host; other script flags stay and an explicit bound wins.
 * @see https://www.chromium.org/developers/how-tos/run-chromium-with-flags/ */
export function boundedBrowserArgumentsV1(given:readonly string[]=[]):string[]{
  const prefix="--js-flags=",flags=given.filter(argument=>argument.startsWith(prefix)).map(argument=>argument.slice(prefix.length));
  if(flags.some(flag=>flag.includes("--max-old-space-size")))return [...given];
  return [...given.filter(argument=>!argument.startsWith(prefix)),prefix+[...flags,`--max-old-space-size=${policy.scriptHeapMegabytes}`].join(" ")];
}

/** 🌐️ Portable software WebGPU browser options shared by repository browser acceptance runners. */
export function browserLaunchOptionsV1():Readonly<{headless:boolean;args:string[]}>{return {headless:policy.headless,args:boundedBrowserArgumentsV1(policy.arguments)};}

/** 🌐️ Launches the repository-selected Playwright through the new headless mode (`channel: "chromium"`), the same mode as the ui launcher (`🖱️ui/🧪️tests/🌐️chromium-launch`): the legacy headless shell never delivers wheel or key input and cannot start WebGPU or downloads on macOS. `options` pass through unchanged except the channel, which is fixed here, and the script heap, which is bounded ({@link boundedBrowserArgumentsV1}). */
export async function launchBrowserV1(options:import("playwright").LaunchOptions={}):Promise<import("playwright").Browser>{
  const {chromium}=await import("playwright");
  return chromium.launch({headless:true,...options,args:boundedBrowserArgumentsV1(options.args),channel:"chromium"});
}
