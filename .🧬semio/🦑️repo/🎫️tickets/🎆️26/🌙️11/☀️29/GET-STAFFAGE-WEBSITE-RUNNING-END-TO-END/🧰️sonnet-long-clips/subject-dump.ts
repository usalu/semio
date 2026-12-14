const adapter: any = (await import(process.argv[2]!)).default;
const scenarios = adapter.scenarios ?? adapter;
console.log(JSON.stringify((await scenarios[process.argv[3]!].subject({})).projection));
