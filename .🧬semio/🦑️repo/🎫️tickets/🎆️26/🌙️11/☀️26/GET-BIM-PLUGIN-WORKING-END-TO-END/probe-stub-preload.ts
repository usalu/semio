import { plugin } from "bun";
plugin({ name: "stub-missing-export", setup(build) {
  build.onLoad({ filter: /💾️state\/📂️data\/🟦️\.ts$/ }, async args => ({ loader: "ts", contents: (await Bun.file(args.path).text()) + "\nexport const readCommittedPersistentDataDirectoryV1 = async (): Promise<never> => { throw Error('stub'); };\n" }));
} });
