export async function load(){return (await import(new URL("./owner.ts",import.meta.url).href)).value;}
