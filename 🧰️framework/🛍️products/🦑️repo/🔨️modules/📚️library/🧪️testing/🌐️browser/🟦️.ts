import schema from "./🧬️schema/🔣️.json" with {type: "json"};
const policy=schema.definitions.Policy.const;

/** 🎭️ The browser tool selected by repository acceptance runners. */
export const PLAYWRIGHT_MODULE_SPECIFIER=policy.moduleSpecifier;

/** 🌐️ Portable software WebGPU browser options shared by repository browser acceptance runners. */
export function browserLaunchOptionsV1():Readonly<{headless:boolean;args:string[]}>{return {headless:policy.headless,args:[...policy.arguments]};}

/** 🌐️ Launches the repository-selected Playwright through the new headless mode (`channel: "chromium"`), the same mode as the ui launcher (`🖱️ui/🧪️tests/🌐️chromium-launch`): the legacy headless shell never delivers wheel or key input and cannot start WebGPU or downloads on macOS. `options` pass through unchanged except the channel, which is fixed here. */
export async function launchBrowserV1(options:import("playwright").LaunchOptions={}):Promise<import("playwright").Browser>{
  const {chromium}=await import("playwright");
  return chromium.launch({headless:true,...options,channel:"chromium"});
}
