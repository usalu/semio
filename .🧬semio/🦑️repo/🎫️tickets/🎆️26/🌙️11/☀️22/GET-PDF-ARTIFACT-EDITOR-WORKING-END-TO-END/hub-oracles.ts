const root = "/Users/ueli/Documents/semio";
const [file, name] = process.argv.slice(2);
const module = await import(`${root}/🌎️hub/🧪️tests/${file}`);
await module[name!](root);
console.log(`PASS ${name}`);
