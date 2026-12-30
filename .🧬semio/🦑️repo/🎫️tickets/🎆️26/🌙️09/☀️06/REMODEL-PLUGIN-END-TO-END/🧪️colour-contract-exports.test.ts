import { expect, test } from "bun:test";
test("ColourPicker resolves every declared shared colour contract", async () => {
 const modules = await Promise.all([import("@semio-tech/ui-contract/colour/spaces"),import("@semio-tech/ui-contract/colour/picker"),import("@semio-tech/ui-contract/colour/harmony"),import("@semio-tech/ui-contract/colour/contrast"),import("@semio-tech/ui-contract/colour/eyedropper")]);
 for (const [module,name] of modules.map((module,index)=>[module,["formatColour","openPicker","harmony","contrastRatio","screenEyedropper"][index]!] as const)) expect(typeof (module as Record<string,unknown>)[name]).toBe("function");
});
